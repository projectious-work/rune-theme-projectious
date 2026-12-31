
export function galleryHash() {
    if (typeof window === 'undefined' || !window.location) return '';
    return decodeURIComponent((window.location.hash || '').replace(/^#/, ''));
}
export function galleryQuery(name) {
    if (typeof window === 'undefined' || !window.location) return '';
    const v = new URLSearchParams(window.location.search).get(name);
    return v ? v.toLowerCase() : '';
}
export function gallerySetHash(story) {
    if (typeof window === 'undefined' || !window.history || !window.location) return;
    const next = story === 'index'
        ? window.location.pathname + window.location.search
        : window.location.pathname + window.location.search + '#' + encodeURIComponent(story);
    try { window.history.replaceState(null, '', next); } catch {}
}
export function gallerySetColorScheme(dark) {
    if (typeof document === 'undefined' || !document.documentElement) return;
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
}
