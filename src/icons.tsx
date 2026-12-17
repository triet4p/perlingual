/**
 * Small inline icons for the practice screen chrome: microphone, theme
 * toggle, playback test, stop, and the brand mark. Decorative only —
 * every button that uses one carries its own text or aria-label.
 */

export function MicIcon() {
  return (
    <svg aria-hidden="true" focusable="false" height="16" viewBox="0 0 24 24" width="16" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" strokeWidth="1.8">
      <rect height="10" rx="3" width="6" x="9" y="3" />
      <path d="M5 11a7 7 0 0 0 14 0" />
      <path d="M12 18v3" />
    </svg>
  );
}

export function MoonIcon() {
  return (
    <svg aria-hidden="true" focusable="false" height="16" viewBox="0 0 24 24" width="16" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" strokeWidth="1.8">
      <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
    </svg>
  );
}

export function SunIcon() {
  return (
    <svg aria-hidden="true" focusable="false" height="16" viewBox="0 0 24 24" width="16" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" strokeWidth="1.8">
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l1.41 1.41M19.07 4.93l1.41 1.41" />
    </svg>
  );
}

export function VolumeIcon() {
  return (
    <svg aria-hidden="true" focusable="false" height="16" viewBox="0 0 24 24" width="16" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" strokeWidth="1.8">
      <path d="M11 5 6 9H2v6h4l5 4V5z" />
      <path d="M15.5 8.5a5 5 0 0 1 0 7" />
      <path d="M18.4 5.6a9 9 0 0 1 0 12.8" />
    </svg>
  );
}

export function StopIcon() {
  return (
    <svg aria-hidden="true" focusable="false" height="16" viewBox="0 0 24 24" width="16" fill="currentColor" stroke="none">
      <rect height="12" rx="2" width="12" x="6" y="6" />
    </svg>
  );
}

export function BrandMark() {
  return (
    <svg aria-hidden="true" focusable="false" height="16" viewBox="0 0 24 24" width="16" fill="none" stroke="currentColor" strokeLinecap="round" strokeWidth="2">
      <path d="M4 10v4M8 7v10M12 4v16M16 7v10M20 10v4" />
    </svg>
  );
}
