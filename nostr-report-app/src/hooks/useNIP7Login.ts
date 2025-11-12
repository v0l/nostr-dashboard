import { useState, useEffect } from "react";
import { Nip7Signer } from "@snort/system";

export function useNIP7Login() {
  const [pubkey, setPubkey] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const login = async () => {
    setLoading(true);
    setError(null);

    try {
      const signer = new Nip7Signer();
      const pk = await signer.getPubKey();
      setPubkey(pk);
      localStorage.setItem("nostr_pubkey", pk);
    } catch (err) {
      const errorMessage =
        err instanceof Error ? err.message : "Failed to login with NIP-07";
      setError(errorMessage);
      console.error("NIP-07 login error:", err);
    } finally {
      setLoading(false);
    }
  };

  const logout = () => {
    setPubkey(null);
    localStorage.removeItem("nostr_pubkey");
    setError(null);
  };

  // Check for saved pubkey on mount
  useEffect(() => {
    const savedPubkey = localStorage.getItem("nostr_pubkey");
    if (savedPubkey) {
      setPubkey(savedPubkey);
    }
  }, []);

  return {
    pubkey,
    loading,
    error,
    login,
    logout,
    isLoggedIn: !!pubkey,
  };
}
