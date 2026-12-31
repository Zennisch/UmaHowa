export function formatPts(value: number): string {
  return Math.round(value).toLocaleString("en-US");
}

export function formatCompactPts(value: number): string {
  const abs = Math.abs(value);
  if (abs >= 1_000_000) {
    return `${(value / 1_000_000).toFixed(2)}M`;
  }
  if (abs >= 1_000) {
    return `${(value / 1_000).toFixed(1)}k`;
  }
  return String(Math.round(value));
}

export function formatSignedPts(value: number): string {
  const prefix = value > 0 ? "+" : "";
  return `${prefix}${Math.round(value).toLocaleString("en-US")}`;
}

export function formatDateRange(firstAt: number, lastAt: number): string {
  const fmt = (unix: number) =>
    new Date(unix * 1000).toLocaleDateString("en-US", {
      month: "short",
      day: "numeric",
    });
  if (firstAt <= 0) return "—";
  const a = fmt(firstAt);
  const b = fmt(lastAt);
  return a === b ? a : `${a} – ${b}`;
}

export function aptitudeGrade(val: number | undefined): string {
  switch (val) {
    case 8:
      return "S";
    case 7:
      return "A";
    case 6:
      return "B";
    case 5:
      return "C";
    case 4:
      return "D";
    case 3:
      return "E";
    case 2:
      return "F";
    case 1:
      return "G";
    default:
      return "—";
  }
}

export function distanceBadgeColor(distanceType: number): string {
  switch (distanceType) {
    case 1:
      return "var(--dist-sprint)";
    case 2:
      return "var(--dist-mile)";
    case 3:
      return "var(--dist-medium)";
    case 4:
      return "var(--dist-long)";
    case 5:
      return "var(--dist-dirt)";
    default:
      return "#64748B";
  }
}

export function rarityColors(rarity: string): { text: string; bg: string; border: string; label: string } {
  switch (rarity) {
    case "unique":
      return {
        text: "var(--rarity-unique)",
        bg: "var(--rarity-unique-bg)",
        border: "#93C5FD",
        label: "UNIQUE",
      };
    case "evolved":
      return {
        text: "var(--rarity-evolved)",
        bg: "var(--rarity-evolved-bg)",
        border: "#F9A8D4",
        label: "EVOLVED",
      };
    case "rare":
      return {
        text: "#B45309",
        bg: "var(--rarity-rare-bg)",
        border: "#FCD34D",
        label: "RARE",
      };
    default:
      return {
        text: "#475569",
        bg: "var(--rarity-normal-bg)",
        border: "#CBD5E1",
        label: "NORMAL",
      };
  }
}
