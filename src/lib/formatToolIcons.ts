import type { FormatToolKind } from './bindings';

function svgDataUri(svg: string): string {
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

function logoTile(body: string): string {
  return svgDataUri(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">` +
      `<rect width="64" height="64" rx="19" fill="#ffffff"/>` +
      `<rect x="0.75" y="0.75" width="62.5" height="62.5" rx="18.25" fill="none" stroke="#0f172a" stroke-opacity="0.12" stroke-width="1.5"/>` +
      body +
      `</svg>`,
  );
}

const JSON_LOGO = logoTile(
  `<defs><linearGradient id="json-grad" gradientUnits="userSpaceOnUse" x1="8" y1="8" x2="56" y2="56"><stop offset="0" stop-color="#22c55e"/><stop offset="1" stop-color="#15803d"/></linearGradient></defs>` +
    `<path d="M23 8H20a6 6 0 0 0-6 6v10.5c0 3-2.4 6-6 7.5 3.6 1.5 6 4.5 6 7.5V50a6 6 0 0 0 6 6h3" fill="none" stroke="url(#json-grad)" stroke-width="4.8" stroke-linecap="round" stroke-linejoin="round"/>` +
    `<path d="M41 8h3a6 6 0 0 1 6 6v10.5c0 3 2.4 6 6 7.5-3.6 1.5-6 4.5-6 7.5V50a6 6 0 0 1-6 6h-3" fill="none" stroke="url(#json-grad)" stroke-width="4.8" stroke-linecap="round" stroke-linejoin="round"/>` +
    `<circle cx="32" cy="32" r="3.6" fill="#16a34a"/>`,
);

const YAML_LOGO = logoTile(
  `<defs><linearGradient id="yaml-grad" gradientUnits="userSpaceOnUse" x1="7" y1="10" x2="58" y2="54"><stop offset="0" stop-color="#e879f9"/><stop offset="1" stop-color="#a21caf"/></linearGradient></defs>` +
    `<rect x="7" y="10" width="10" height="10" rx="3.2" fill="url(#yaml-grad)"/>` +
    `<path d="M22 15h32" fill="none" stroke="url(#yaml-grad)" stroke-width="4.8" stroke-linecap="round"/>` +
    `<rect x="16" y="27" width="10" height="10" rx="3.2" fill="url(#yaml-grad)"/>` +
    `<path d="M31 32h25" fill="none" stroke="url(#yaml-grad)" stroke-width="4.8" stroke-linecap="round"/>` +
    `<rect x="16" y="44" width="10" height="10" rx="3.2" fill="url(#yaml-grad)"/>` +
    `<path d="M31 49h18" fill="none" stroke="url(#yaml-grad)" stroke-width="4.8" stroke-linecap="round"/>`,
);

export const FORMAT_TOOL_ICONS: Record<FormatToolKind, string> = {
  json: JSON_LOGO,
  yaml: YAML_LOGO,
};
