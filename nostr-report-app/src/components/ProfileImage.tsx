import { useUserProfile } from "@snort/system-react";

interface ProfileImageProps {
  pubkey: string;
  size?: number;
  showName?: boolean;
  className?: string;
}

export function ProfileImage({
  pubkey,
  size = 40,
  showName = true,
  className = "",
}: ProfileImageProps) {
  const profile = useUserProfile(pubkey);

  const displayName =
    profile?.name || profile?.display_name || pubkey.slice(0, 8);
  const imageUrl = profile?.picture;

  return (
    <div className={`flex items-center gap-2 ${className}`}>
      <div
        className="rounded-full bg-neutral-700 flex items-center justify-center overflow-hidden border-2 border-neutral-600"
        style={{ width: size, height: size, minWidth: size }}
      >
        {imageUrl ? (
          <img
            src={imageUrl}
            alt={displayName}
            className="w-full h-full object-cover"
            onError={(e) => {
              // Fallback to placeholder on image load error
              e.currentTarget.style.display = "none";
            }}
          />
        ) : (
          <div
            className="text-neutral-400 font-bold"
            style={{ fontSize: size / 2.5 }}
          >
            {displayName[0]?.toUpperCase()}
          </div>
        )}
      </div>
      {showName && (
        <span className="text-neutral-100 text-sm font-medium truncate">
          {displayName}
        </span>
      )}
    </div>
  );
}
