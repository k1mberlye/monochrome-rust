import { expect, test, describe, vi } from 'vitest';
import * as utils from '../utils.js';
import * as storage from '../storage.js';
import { waveformGenerator } from '../waveform.js';

vi.mock('../ModernSettings.js', () => ({
    modernSettings: {
        filenameTemplate: '{artist} - {album} - {trackNumber} - {title}',
    },
}));

vi.mock('../icons.js', () => ({
    SVG_ATMOS: () => '<svg>atmos</svg>',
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
