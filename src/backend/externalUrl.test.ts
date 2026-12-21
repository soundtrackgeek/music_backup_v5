import { describe, expect, it } from "vitest";

import { normalizeAllowedExternalUrl } from "./externalUrl";

describe("external URL policy", () => {
  it("allows supported MusicBrainz pages and numeric Tidal albums", () => {
    expect(
      normalizeAllowedExternalUrl(
        "https://musicbrainz.org/release-group/1234?source=wish-list",
      ),
    ).toBe("https://musicbrainz.org/release-group/1234?source=wish-list");
    expect(
      normalizeAllowedExternalUrl("https://tidal.com/browse/album/123456"),
    ).toBe("https://tidal.com/browse/album/123456");
  });

  it("rejects lookalike hosts, non-HTTPS URLs, and non-numeric album paths", () => {
    for (const url of [
      "https://tidal.com.evil.example/album/123456",
      "http://tidal.com/browse/album/123456",
      "https://tidal.com/browse/album/not-a-number",
      "https://tidal.com/artist/123456",
    ]) {
      expect(() => normalizeAllowedExternalUrl(url)).toThrow(
        /Only supported MusicBrainz pages and numeric Tidal album URLs/,
      );
    }
  });
});
