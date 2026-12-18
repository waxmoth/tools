// View rules for the sitbreak panel countdown. Kept free of Shell imports so
// it can be checked with plain gjs (see tools/sitbreak/README.md).

export const STALE_SECONDS = 10;

export const ICONS = {
    warn: 'appointment-soon-symbolic',
    idle: 'user-idle-symbolic',
    paused: 'media-playback-pause-symbolic',
    break: 'appointment-soon-symbolic',
};

export const STATE_CLASSES = [
    'sitbreak-warn',
    'sitbreak-idle',
    'sitbreak-paused',
    'sitbreak-break',
];

/**
 * Turn a status snapshot from the daemon into what the panel should show.
 * Returns null when nothing should be visible.
 */
export function pickView(info, nowSeconds = Math.floor(Date.now() / 1000)) {
    const panel = info?.panel;
    if (!panel || !panel.text || panel.state === 'off')
        return null;

    const age = nowSeconds - (info.updated_at ?? 0);
    if (age > STALE_SECONDS || age < -STALE_SECONDS)
        return null;

    const classes = [`sitbreak-${panel.state}`];
    if (panel.urgent)
        classes.push('sitbreak-urgent');

    return {
        text: panel.text,
        icon: ICONS[panel.state] ?? ICONS.warn,
        classes,
        status: panel.status ?? '',
        details: panel.details ?? [],
        labels: panel.labels ?? null,
        state: panel.state,
        paused: panel.state === 'paused',
    };
}
