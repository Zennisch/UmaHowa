import { useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { useAssetIcon } from "../../hooks/useTeamTrials";
import type { IconKind } from "../../bindings";

interface AssetImageProps {
  kind: IconKind;
  id: number;
  size: number;
  colorMain?: string;
  alt?: string;
  className?: string;
}

export function AssetImage({
  kind,
  id,
  size,
  colorMain = "#64748B",
  alt = "",
  className = "",
}: AssetImageProps) {
  const { data: localPath } = useAssetIcon(kind, id);
  const [failed, setFailed] = useState(false);

  if (localPath && !failed) {
    return (
      <img
        src={convertFileSrc(localPath)}
        alt={alt}
        width={size}
        height={size}
        onError={() => setFailed(true)}
        className={`object-cover ${className}`}
        style={{ width: size, height: size }}
      />
    );
  }

  // Fallback Silhouette matching Figma design
  if (kind === "chara") {
    return (
      <div
        className={`flex items-center justify-center rounded-lg overflow-hidden shrink-0 ${className}`}
        style={{
          width: size,
          height: size,
          backgroundColor: `${colorMain}20`,
          border: `1.5px solid ${colorMain}55`,
        }}
      >
        <svg
          width={Math.round(size * 0.68)}
          height={Math.round(size * 0.68)}
          viewBox="0 0 24 24"
          fill="none"
          aria-hidden="true"
        >
          <path
            d="M7 5L9.5 8.5C10.3 8.2 11.1 8 12 8C12.9 8 13.7 8.2 14.5 8.5L17 5L16.4 10.2C16.8 10.9 17 11.7 17 12.5C17 14.7 14.8 16.5 12 16.5C9.2 16.5 7 14.7 7 12.5C7 11.7 7.2 10.9 7.6 10.2L7 5Z"
            fill={colorMain}
            fillOpacity="0.45"
          />
          <path
            d="M6 21C6.5 18.2 9 17 12 17C15 17 17.5 18.2 18 21H6Z"
            fill={colorMain}
            fillOpacity="0.45"
          />
        </svg>
      </div>
    );
  }

  return (
    <div
      className={`flex items-center justify-center rounded-md shrink-0 ${className}`}
      style={{
        width: size,
        height: size,
        backgroundColor: `${colorMain}18`,
      }}
    >
      <svg
        width={Math.round(size * 0.56)}
        height={Math.round(size * 0.56)}
        viewBox="0 0 20 20"
        fill="none"
        aria-hidden="true"
      >
        <path
          d="M10 2L12.4 7.1L18 7.9L14 11.8L14.9 17.4L10 14.8L5.1 17.4L6 11.8L2 7.9L7.6 7.1L10 2Z"
          fill={colorMain}
          fillOpacity="0.55"
        />
      </svg>
    </div>
  );
}
