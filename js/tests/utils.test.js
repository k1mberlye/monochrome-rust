import { expect, test, describe, vi } from 'vitest';
import * as utils from '../utils.js';
import * as storage from '../storage.js';
import { waveformGenerator } from '../waveform.js';

vi.mock('../ModernSettings.js', () => ({
    BulkDownloadMethod: {
        Zip: 'zip',
        Folder: 'folder',
        Individual: 'individual',
        LocalMedia: 'local',
    },
    modernSettings: {
        filenameTemplate: '{artist} - {album} - {trackNumber} - {title}',
    },
}));

vi.mock('../icons.js', () => ({
    SVG_ATMOS: () => '<svg>atmos</svg>',
    SVG_ALIGN_LEFT: '<svg></svg>',
    SVG_ANIMATE_SPIN: '<svg></svg>',
    SVG_APPLE: '<svg></svg>',
    SVG_BIN: '<svg></svg>',
    SVG_CALENDAR: '<svg></svg>',
    SVG_CHECK: '<svg></svg>',
    SVG_CHECKBOX: '<svg></svg>',
    SVG_CHECKBOX_CHECKED: '<svg></svg>',
    SVG_CLOCK: '<svg></svg>',
    SVG_CLOSE: '<svg></svg>',
    SVG_DISC: '<svg></svg>',
    SVG_DOWNLOAD: '<svg></svg>',
    SVG_DOWNLOADED: '<svg></svg>',
    SVG_EYE: '<svg></svg>',
    SVG_EYE_OFF: '<svg></svg>',
    SVG_GRIP: '<svg></svg>',
    SVG_FACEBOOK: '<svg></svg>',
    SVG_FOLDER_PLUS: '<svg></svg>',
    SVG_GLOBE: '<svg></svg>',
    SVG_HAND_HEART: '<svg></svg>',
    SVG_HEART: '<svg></svg>',
    SVG_HEART_FILLED: '<svg></svg>',
    SVG_HOUSE: '<svg></svg>',
    SVG_INFO: '<svg></svg>',
    SVG_INSTAGRAM: '<svg></svg>',
    SVG_KEYBOARD: '<svg></svg>',
    SVG_LEFT_ARROW: '<svg></svg>',
    SVG_LIBRARY: '<svg></svg>',
    SVG_LINK: '<svg></svg>',
    SVG_LIST: '<svg></svg>',
    SVG_LOG_IN: '<svg></svg>',
    SVG_LOG_OUT: '<svg></svg>',
    SVG_MAXIMIZE: '<svg></svg>',
    SVG_MENU: '<svg></svg>',
    SVG_MIC: '<svg></svg>',
    SVG_MINUS: '<svg></svg>',
    SVG_MIX: '<svg></svg>',
    SVG_MONITOR: '<svg></svg>',
    SVG_MOON: '<svg></svg>',
    SVG_MOVE_DOWN: '<svg></svg>',
    SVG_MOVE_UP: '<svg></svg>',
    SVG_MUSIC: '<svg></svg>',
    SVG_MUTE: '<svg></svg>',
    SVG_OFFLINE: '<svg></svg>',
    SVG_PALETTE: '<svg></svg>',
    SVG_PAUSE: '<svg></svg>',
    SVG_PAUSE_LARGE: '<svg></svg>',
    SVG_PENCIL: '<svg></svg>',
    SVG_PLAY: '<svg></svg>',
    SVG_PLAY_LARGE: '<svg></svg>',
    SVG_PLUS: '<svg></svg>',
    SVG_RADIO: '<svg></svg>',
    SVG_REPEAT: '<svg></svg>',
    SVG_REPEAT_ONE: '<svg></svg>',
    SVG_RESET: '<svg></svg>',
    SVG_RIGHT_ARROW: '<svg></svg>',
    SVG_SEARCH: '<svg></svg>',
    SVG_SETTINGS: '<svg></svg>',
    SVG_SHARE: '<svg></svg>',
    SVG_SHUFFLE: '<svg></svg>',
    SVG_SKIP_BACK: '<svg></svg>',
    SVG_SKIP_FORWARD: '<svg></svg>',
    SVG_SLIDERS: '<svg></svg>',
    SVG_SORT: '<svg></svg>',
    SVG_SOUNDCLOUD: '<svg></svg>',
    SVG_SPARKLES: '<svg></svg>',
    SVG_SQUARE_PEN: '<svg></svg>',
    SVG_STORE: '<svg></svg>',
    SVG_SUN: '<svg></svg>',
    SVG_TRASH: '<svg></svg>',
    SVG_TRIANGLE_ALERT: '<svg></svg>',
    SVG_TWITTER: '<svg></svg>',
    SVG_FILE_EXPORT: '<svg></svg>',
    SVG_UPLOAD: '<svg></svg>',
    SVG_USER: '<svg></svg>',
    SVG_USER_PLUS: '<svg></svg>',
    SVG_VIDEO: '<svg></svg>',
    SVG_VOLUME: '<svg></svg>',
    SVG_VOLUME_1: '<svg></svg>',
    SVG_YOUTUBE: '<svg></svg>',
    SVG_LANGUAGES: '<svg></svg>',
    SVG_ELLIPSIS: '<svg></svg>',
    SVG_SPEECH: '<svg></svg>',
}));

// Browser Mode: spy on the real module instead of using an async factory.
vi.mock('../storage.js', { spy: true });

vi.mocked(storage.qualityBadgeSettings.isEnabled).mockReturnValue(true);
vi.mocked(storage.coverArtSizeSettings.getSize).mockReturnValue('1280');
vi.mocked(storage.trackDateSettings.useAlbumYear).mockReturnValue(false);

describe('utils.js', () => {
    describe('debounce', () => {
        test('can cancel a pending invocation', () => {
            vi.useFakeTimers();
            const callback = vi.fn();
            const debounced = utils.debounce(callback, 200);

            debounced('query');
            debounced.cancel();
            vi.advanceTimersByTime(200);

            expect(callback).not.toHaveBeenCalled();
            vi.useRealTimers();
        });
    });

    describe('buildErrorReportUrl', () => {
        test('prefills a GitHub issue and redacts unified playback credentials', () => {
            const reportUrl = new URL(
                utils.buildErrorReportUrl('Could not find Audio Source', {
                    track: {
                        id: '12345',
                        title: 'Example Song',
                        artist: 'Example Artist',
                        album: 'Example Album',
                        isrc: 'GBTEST123456',
                    },
                    status: 502,
                    response: {
                        error: 'upstream unavailable',
                        token: 'secret-token',
                        playbackUrl: 'https://example.test/audio?signature=secret',
                    },
                })
            );

            expect(reportUrl.hostname).toBe('github.com');
            expect(reportUrl.pathname).toBe('/monochrome-music/monochrome/issues/new');
            const body = reportUrl.searchParams.get('body');
            expect(body).toContain('[redacted]');
            expect(body).not.toContain('secret-token');
            expect(body).not.toContain('signature=secret');
        });
    });
});
