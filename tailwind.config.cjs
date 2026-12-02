const { dirname, join } = require("node:path");

const rainUiRoot = dirname(require.resolve("rain-ui/package.json"));
const rainUiPreset = require(join(rainUiRoot, "dist/tailwind-preset.cjs"));

/** @type {import('tailwindcss').Config} */
module.exports = {
  presets: [rainUiPreset],
  darkMode: ["class"],
  content: [
    "./index.html",
    "./src/**/*.{ts,tsx}",
    join(rainUiRoot, "dist/**/*.js"),
  ],
  theme: {
    extend: {
      borderRadius: {
        control: "var(--radius-control)",
        panel: "var(--radius-panel)",
        overlay: "var(--radius-overlay)",
        nested: "calc(var(--radius-panel) - 4px)",
        lg: "var(--radius-panel)",
        md: "calc(var(--radius-panel) - 2px)",
        sm: "var(--radius-control)",
      },
    },
  },
  plugins: [require("tailwindcss-animate")],
};
