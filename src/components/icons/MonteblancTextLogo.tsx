import { MountainGlyph } from "./MountainMark";

const productName = "Monteblanc";

const MonteblancTextLogo = ({
  width,
  height,
  className,
  showMark = true,
}: {
  width?: number;
  height?: number;
  className?: string;
  showMark?: boolean;
}) => (
  <svg
    width={width}
    height={height}
    className={className}
    viewBox={showMark ? "0 0 260 46" : "46 0 214 46"}
    xmlns="http://www.w3.org/2000/svg"
    role="img"
    aria-label={productName}
  >
    {showMark && (
      <g transform="translate(0 4) scale(1.65)">
        <MountainGlyph />
      </g>
    )}
    <text
      x="48"
      y="34"
      fill="currentColor"
      fontFamily="system-ui, sans-serif"
      fontSize="34"
      fontWeight="760"
      letterSpacing="-1.25"
    >
      {productName}
    </text>
  </svg>
);

export default MonteblancTextLogo;
