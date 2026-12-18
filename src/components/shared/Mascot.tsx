import React from "react";
import { MountainMark } from "../icons/MountainMark";

interface MascotProps {
  /** Height in px. */
  size: number;
  animation?: "wave" | "slap" | null;
}

/** The summit mark doubles as the onboarding character. */
export const Mascot: React.FC<MascotProps> = ({ size, animation = null }) => (
  <span
    style={{ width: size, height: size }}
    className={`relative block origin-[50%_80%] select-none ${animation === "wave" ? "animate-wave" : animation === "slap" ? "animate-slap" : ""}`}
  >
    <MountainMark width={size} height={size} />
  </span>
);
