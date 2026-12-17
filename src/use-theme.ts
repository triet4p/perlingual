/**
 * The light/dark choice for the practice screen, applied to the
 * document element and remembered across launches when storage
 * allows it. A denied storage write only loses the preference
 * across launches; the current choice still applies.
 */
import { useCallback, useState } from "react";

export function useTheme() {
  const [theme, setTheme] = useState<"light" | "dark">(() =>
    document.documentElement.dataset.theme === "dark" ? "dark" : "light",
  );
  const toggleTheme = useCallback(() => {
    const next = theme === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = next;
    try {
      window.localStorage.setItem("perlingual-theme", next);
    } catch {
      // A denied storage write only loses the preference across launches.
    }
    setTheme(next);
  }, [theme]);

  return { theme, toggleTheme };
}
