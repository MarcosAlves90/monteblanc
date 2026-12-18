import type { SVGProps } from "react";

export const MountainGlyph = () => (
  <>
    <path fill="#4C90BD" d="M1 20 12 3l11 17H1Z" />
    <path fill="#2E6591" d="M12 3l11 17h-7l-3.4-7.2L14 10l-2-7Z" />
    <path
      fill="#DFF5FF"
      d="M7.6 9.8 12 3l5.4 8.4-3.1-1.1-2.2 2.5-2.2-2-2.3 1.5V9.8Z"
    />
  </>
);

export const MountainMark = ({
  width = 24,
  height = 24,
  outline = false,
  ...props
}: SVGProps<SVGSVGElement> & { outline?: boolean }) => (
  <svg
    viewBox="0 0 24 24"
    width={width}
    height={height}
    aria-hidden="true"
    {...props}
  >
    {outline ? (
      <path
        d="M2 20 12 4l10 16H2Z M8 10.4l2.2 2.1 2.1-2.1 4 1.6"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.75"
        strokeLinejoin="round"
        strokeLinecap="round"
      />
    ) : (
      <MountainGlyph />
    )}
  </svg>
);
