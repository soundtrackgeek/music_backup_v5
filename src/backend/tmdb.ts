import { commands } from "../bindings";
import type {
  AlbumTmdbCreditsResponse,
  SaveTmdbCredentialsRequest,
  TmdbConnectionTestResult,
  TmdbCredentialStatus,
  TmdbPersonChartRequest,
  TmdbPersonChartResponse,
  TmdbScoreAlbumsRequest,
  TmdbScoreAlbumsResponse,
  TmdbScoreSyncStatus,
  TmdbScoreSyncSummary,
  TmdbSearchCandidate,
} from "../bindings";
import { isTauriRuntime } from "./tauriClient";

export async function getTmdbCredentialStatus(): Promise<TmdbCredentialStatus> {
  if (!isTauriRuntime()) {
    return {
      configured: false,
      readAccessTokenConfigured: false,
      apiKeyConfigured: false,
      source: "none",
    };
  }
  return commands.getTmdbCredentialStatus();
}

export async function saveTmdbCredentials(
  input: SaveTmdbCredentialsRequest,
): Promise<TmdbCredentialStatus> {
  return commands.saveTmdbCredentials(input);
}

export async function deleteTmdbCredentials(): Promise<TmdbCredentialStatus> {
  return commands.deleteTmdbCredentials();
}

export async function testTmdbConnection(): Promise<TmdbConnectionTestResult> {
  return commands.testTmdbConnection();
}

export async function getTmdbScoreSyncStatus(): Promise<TmdbScoreSyncStatus> {
  if (!isTauriRuntime()) {
    return {
      eligibleAlbums: 0,
      matchedAlbums: 0,
      unmatchedAlbums: 0,
      ignoredAlbums: 0,
      pendingAlbums: 0,
      movieMatches: 0,
      tvMatches: 0,
      basedOnBookMatches: 0,
      totalPeople: 0,
    };
  }
  return commands.getTmdbScoreSyncStatus();
}

export async function startTmdbScoreCredits(
  limit = 50,
  retryUnmatched = false,
): Promise<number> {
  return commands.startTmdbScoreCredits(limit, retryUnmatched);
}

export async function syncTmdbScoreCredits(
  limit = 50,
  retryUnmatched = false,
): Promise<TmdbScoreSyncSummary> {
  return commands.syncTmdbScoreCredits(limit, retryUnmatched);
}

export async function getAlbumTmdbCredits(
  albumId: string,
): Promise<AlbumTmdbCreditsResponse> {
  if (!isTauriRuntime()) {
    return {
      albumId,
      eligibleScore: false,
      albumTitle: null,
      albumArtist: null,
      albumYear: null,
      canonicalGenre: null,
      matchInfo: null,
      directors: [],
      creators: [],
      writers: [],
      actors: [],
      composers: [],
    };
  }
  return commands.getAlbumTmdbCredits(albumId);
}

export async function fetchAlbumTmdbCredits(
  albumId: string,
  forceRefresh = false,
): Promise<AlbumTmdbCreditsResponse> {
  return commands.fetchAlbumTmdbCredits(albumId, forceRefresh);
}

export async function searchTmdbTitles(
  query: string,
  mediaType: string | null = null,
  year: number | null = null,
): Promise<TmdbSearchCandidate[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return commands.searchTmdbTitles(query, mediaType, year);
}

export async function setAlbumTmdbMatch(
  albumId: string,
  mediaType: "movie" | "tv",
  tmdbId: number,
): Promise<AlbumTmdbCreditsResponse> {
  return commands.setAlbumTmdbMatch(albumId, mediaType, tmdbId);
}

export async function clearAlbumTmdbMatch(
  albumId: string,
  ignore = false,
): Promise<AlbumTmdbCreditsResponse> {
  return commands.clearAlbumTmdbMatch(albumId, ignore);
}

export async function getTmdbPersonChart(
  request: TmdbPersonChartRequest,
): Promise<TmdbPersonChartResponse> {
  if (!isTauriRuntime()) {
    return { rows: [], totalCount: 0 };
  }
  return commands.getTmdbPersonChart(request);
}

export async function getTmdbScoreAlbums(
  request: TmdbScoreAlbumsRequest,
): Promise<TmdbScoreAlbumsResponse> {
  if (!isTauriRuntime()) {
    return { rows: [], totalCount: 0 };
  }
  return commands.getTmdbScoreAlbums(request);
}
