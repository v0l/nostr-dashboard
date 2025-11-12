use crate::StatObject;
use anyhow::Result;
use anyhow::bail;
use async_trait::async_trait;
use log::info;
use nostr_archive_cursor::NostrEvent;
use petgraph::Direction;
use petgraph::algo::page_rank::parallel_page_rank;
use petgraph::dot::{Config, Dot};
use petgraph::graphmap::DiGraphMap;
use serde::{Deserialize, Serialize};
use serde_bytes::ByteArray;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::Cursor;
use std::path::Path;
use std::time::Instant;
use thousands::Separable;

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct PubkeyTrust {
    pub zap: f32,
    pub follow: f32,
    pub report: f32,
}

/// Pre-computed stats for use in reports
#[derive(Default, Debug)]
pub struct PreCursor {
    data: PreCursorData,
    social_graph: DiGraphMap<[u8; 32], PubkeyTrust>,
    /// Page rank threshold for trusted status
    trusted_rank_threshold: f32,
}

#[derive(Serialize, Deserialize, Default, Debug)]
struct PreCursorData {
    /// Global follow list calculations
    follows: HashMap<ByteArray<32>, (u64, Vec<ByteArray<32>>)>,
    /// Computed page rank for each pubkey
    page_rank: HashMap<ByteArray<32>, f64>,
}

impl PreCursor {
    pub fn new() -> Self {
        Self {
            data: Default::default(),
            social_graph: Default::default(),
            trusted_rank_threshold: 0.0,
        }
    }

    /// If the pubkey is estimated to be a real user (top 20% percentile)
    pub fn is_trusted(&self, pubkey: &str) -> bool {
        if self.data.page_rank.is_empty() {
            return false;
        }
        let score = self.trust_score(pubkey);
        score >= self.trusted_rank_threshold
    }

    /// Get PageRank score at given percentile
    fn page_rank_percentile(&self, percentile: f32) -> f32 {
        if self.data.page_rank.is_empty() {
            return 0.0;
        }

        let mut scores: Vec<f64> = self.data.page_rank.values().copied().collect();
        scores.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let index = ((scores.len() as f32 * percentile) as usize).min(scores.len() - 1);
        scores[index] as f32
    }

    /// Absolute trust score using PageRank
    pub fn trust_score(&self, pubkey: &str) -> f32 {
        let pubkey: [u8; 32] = if let Some(p) = hex::decode(pubkey)
            .ok()
            .and_then(|v| v.as_slice().try_into().ok())
        {
            p
        } else {
            return 0.0;
        };

        *self.data.page_rank.get(&pubkey).unwrap_or(&0.0) as f32
    }

    pub fn follower_count(&self, pubkey: [u8; 32]) -> usize {
        let followers = self
            .social_graph
            .edges_directed(pubkey, Direction::Incoming);
        followers.count()
    }

    fn build_graph(&mut self) {
        self.social_graph.clear();

        let graph_start = Instant::now();
        for (pk_a, (_, l)) in self.data.follows.iter() {
            for pk_b in l {
                self.social_graph.add_edge(
                    **pk_a,
                    **pk_b,
                    PubkeyTrust {
                        zap: 0.0,
                        follow: 1.0,
                        report: 0.0,
                    },
                );
            }
        }

        self.dump_social_graph();
        info!(
            "Built social graph in {:.3}s",
            graph_start.elapsed().as_secs_f32()
        );
    }

    fn dump_social_graph(&self) {
        const TOP_N: usize = 100;
        // Create filtered graph with top TOP_N nodes by follower count
        let mut node_follower_counts: Vec<_> = self
            .social_graph
            .nodes()
            .map(|node| (node, self.follower_count(node)))
            .collect();
        node_follower_counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));

        let top_nodes: HashSet<_> = node_follower_counts
            .iter()
            .take(TOP_N)
            .map(|(node, _)| *node)
            .collect();

        let filtered_graph: DiGraphMap<[u8; 32], PubkeyTrust> = DiGraphMap::from_edges(
            self.social_graph
                .all_edges()
                .filter(|(a, b, _)| top_nodes.contains(a) && top_nodes.contains(b)),
        );

        let dot_content = format!(
            "{:?}",
            Dot::with_attr_getters(
                &filtered_graph,
                &[Config::EdgeNoLabel, Config::NodeNoLabel],
                &|_, _| "".to_string(),
                &|_, (pubkey, _)| format!("label=\"{}\" shape=\"circle\"", &hex::encode(pubkey))
            )
        );
        std::fs::write("social.dot", dot_content).expect("Unable to write file");
    }

    fn compute_page_rank(&mut self) {
        // Compute and store PageRank
        let page_rank_start = Instant::now();

        // if the social graph isn't built yet, build that first
        if self.social_graph.node_count() == 0 {
            self.build_graph();
        }

        // Quality remains good for trust ranking purposes
        let scores = parallel_page_rank(&self.social_graph, 0.7, 10, None);
        // Map scores to nodes
        self.data.page_rank = scores
            .into_iter()
            .zip(self.social_graph.nodes())
            .map(|(score, node)| (ByteArray::from(node), score))
            .collect();
        self.trusted_rank_threshold = self.page_rank_percentile(0.2);
        if self
            .data
            .page_rank
            .values()
            .all(|v| *v as f32 == self.trusted_rank_threshold)
        {
            panic!("All scores are the same, something is very wrong");
        }
        info!(
            "Built page rank in {:.3}s ({} nodes)",
            page_rank_start.elapsed().as_secs_f32(),
            self.data.page_rank.len().separate_with_commas()
        );
    }

    pub fn follows_len(&self) -> usize {
        self.data.follows.len()
    }

    pub fn pagerank_len(&self) -> usize {
        self.data.page_rank.len()
    }

    /// Get top N pubkeys by PageRank score
    pub fn top_pagerank(&self, n: usize) -> Vec<(String, f64)> {
        let mut entries: Vec<(String, f64)> = self
            .data
            .page_rank
            .iter()
            .map(|(pk, score)| (hex::encode(**pk), (*score) * 1000.0))
            .collect();

        entries.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        entries
    }

    /// Get top N pubkeys by follower count
    pub fn top_by_followers(&self, n: usize) -> Vec<(String, usize)> {
        let mut entries: Vec<(String, usize)> = self
            .social_graph
            .nodes()
            .map(|node| (hex::encode(node), self.follower_count(node)))
            .collect();

        entries.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        entries.into_iter().take(n).collect()
    }

    pub fn rebuild(&mut self) {
        self.compute_page_rank();
    }
}

#[async_trait]
impl StatObject for PreCursor {
    fn name(&self) -> &'static str {
        "precursor"
    }

    fn incr(&mut self, ev: &NostrEvent) {
        if ev.kind != 3 {
            return;
        }

        let pubkey: [u8; 32] = if let Some(p) = hex::decode(&ev.pubkey)
            .ok()
            .and_then(|v| v.as_slice().try_into().ok())
        {
            p
        } else {
            return;
        };
        let pubkey = ByteArray::from(pubkey);

        let fx = self
            .data
            .follows
            .entry(pubkey)
            .or_insert((ev.created_at, Vec::new()));

        if fx.0 < ev.created_at {
            let follows = ev
                .tags
                .iter()
                .filter(|t| t.get(0).map(|x| x.as_str()) == Some("p"))
                .map_while(|t| {
                    if let Some(k) = t.get(1)
                        && k.len() == 64
                        && let Ok(d) = hex::decode(k)
                        && let Ok(dd) = <&[u8] as TryInto<[u8; 32]>>::try_into(d.as_slice())
                    {
                        Some(ByteArray::from(dd))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();

            fx.1 = follows;
            fx.0 = ev.created_at;
        }
    }

    async fn save(&mut self, base: &Path) -> Result<()> {
        let path = base.join("precursor.dat");

        // compute page rank before saving
        // this should only be the case when generating the precursor from scratch
        if self.data.page_rank.is_empty() {
            self.compute_page_rank();
        }

        let buf = rmp_serde::to_vec(&self.data)?;
        tokio::fs::write(path, buf).await?;
        Ok(())
    }

    async fn load(&mut self, base: &Path) -> Result<()> {
        let path = base.join("precursor.dat");
        if !path.exists() {
            bail!("precursor.dat does not exist, please generate it first!");
        }

        let data = tokio::fs::read(path).await?;
        self.data = rmp_serde::from_slice(&data)?;
        self.build_graph();
        self.trusted_rank_threshold = self.page_rank_percentile(0.2);
        Ok(())
    }
}

impl fmt::Display for PreCursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let follow_lists = self.data.follows.len();
        let nodes = self.social_graph.node_count();
        let ranks = self.data.page_rank.len();
        write!(
            f,
            "follow_lists={}, social_graph_nodes={}, page_rank={}",
            follow_lists.separate_with_commas(),
            nodes.separate_with_commas(),
            ranks.separate_with_commas()
        )
    }
}
