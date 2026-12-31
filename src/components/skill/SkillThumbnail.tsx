import { AssetImage } from "../layout/AssetImage";
import { rarityColors } from "../../lib/format";

interface SkillThumbnailProps {
  iconId: number;
  rarity: string;
  size?: number;
}

export function SkillThumbnail({ iconId, rarity, size = 32 }: SkillThumbnailProps) {
  const palette = rarityColors(rarity);

  return (
    <div
      className="rounded-lg p-0.5 shrink-0 flex items-center justify-center"
      style={{
        width: size,
        height: size,
        backgroundColor: palette.bg,
        border: `1.5px solid ${palette.border}`,
      }}
    >
      <AssetImage
        kind="skill"
        id={iconId}
        size={size - 6}
        colorMain={palette.text}
        className="rounded"
      />
    </div>
  );
}
