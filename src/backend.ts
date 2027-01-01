import { filterRankedChartRows, type ChartLiveFilters, type RankedChartRow } from "./app/chartLiveFilters";
import { getPreviewListeningTracks } from "./backend/listening";
import { previewActivity, registerPreviewControl } from "./backend/activity";
import { previewArtistId } from "./backend/artistIdentity";
import { matchesArtistInfo } from "./app/artistInfo";
import { artworkUrl, invalidateArtwork, type ThumbnailSize } from "./backend/artwork";
import { commands, events } from "./bindings";
import type { ArtistAutoResolveResult } from "./bindings";
import { completed } from "./backend/complete";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

import {
  isTauriRuntime,
  openUrl,
  selectDirectory,
  type UnlistenFn,
} from "./backend/tauriClient";
export { isTauriRuntime } from "./backend/tauriClient";
import { createSoulseekSearchClientId } from "./backend/soulseek";
import {
  defaultBillboardSinglesSourcePath,
  defaultBillboardSourcePath,
  defaultVgListaAlbumSourcePath,
  defaultVgListaSinglesSourcePath,
  defaultOfficialUkAlbumSourcePath,
  defaultOfficialUkSinglesSourcePath,
  defaultTiISkuddetSourcePath,
  defaultNorsktoppenSourcePath,
  defaultCoverSourcePath,
  defaultImportSourcePath,
  defaultMusicBrainzCachePath,
  defaultMusicBrainzOverlaySyncPath,
  defaultMusicDoctorDatabasePath,
  defaultSettings,
  cacheSettings,
  loadCachedSettings,
  normalizeArtistKey,
  normalizeGenreKey,
  normalizeMusicBrainzCachePath,
  normalizeSettings,
  settingsStorageKey,
} from "./backend/normalization";
import {
  createRequest,
  normalizeBrowseRequestForClient,
  normalizeSavedChartForClient,
  normalizeSavedChartsForClient,
  normalizeSavedSearchForClient,
  normalizeSavedSearchesForClient,
} from "./app/requests";
import { scoreGenreGroup } from "./app/genreGroups";
import { canonicalCountryCode } from "./app/countryNames";
import { normalizeAllowedExternalUrl } from "./backend/externalUrl";
import {
  applyMockArtistOriginCountry,
  emitMockMusicBrainzArtistInfoProgress,
  emitMockMusicBrainzOriginProgress,
  emitMockMusicToolProgress,
  mockArtistInfoForArtist,
  mockArtistInfoProgress,
  mockArtistInfoProgressHandlers,
  mockArtists,
  mockCountryNameFromCode,
  mockDatabaseBackups,
  mockDiscovery,
  mockGenres,
  mockImportRuns,
  mockMusicBrainzArtistInfoPreviewRows,
  mockMusicBrainzArtistInfoRun,
  mockMusicBrainzArtistInfoStatus,
  mockMusicBrainzCacheStatus,
  mockMusicBrainzDiscographies,
  mockMusicBrainzOriginCountryStatus,
  mockMusicBrainzOriginPreviewRows,
  mockMusicBrainzOriginRun,
  mockMusicBrainzOverlaySyncLog,
  mockMusicToolIssues,
  mockMusicTools,
  mockMusicToolProgressHandlers,
  mockOriginForArtist,
  mockOriginProgress,
  mockOriginProgressHandlers,
  mockRows,
  mockTimelineCoverUrls,
  mockAiSnapshots,
  mockSavedCharts,
  mockSavedSearches,
  mockSettings,
  mockStatistics,
  mockStatus,
  setMockMusicBrainzOverlaySyncLog,
  setMockMusicToolIssues,
  setMockMusicTools,
  setMockSavedCharts,
  setMockAiSnapshots,
  setMockSavedSearches,
  setMockSettings,
  type MusicBrainzArtistInfoFields,
} from "./backend/webPreview";
import {
  mockMusicMap,
  mockMusicMapDetails,
  mockMusicMapRefresh,
} from "./backend/musicMapPreview";
export {
  defaultBillboardSinglesSourcePath,
  defaultBillboardSourcePath,
  defaultVgListaAlbumSourcePath,
  defaultVgListaSinglesSourcePath,
  defaultOfficialUkAlbumSourcePath,
  defaultOfficialUkSinglesSourcePath,
  defaultTiISkuddetSourcePath,
  defaultNorsktoppenSourcePath,
  defaultCoverSourcePath,
  defaultImportSourcePath,
  defaultMusicBrainzCachePath,
  defaultMusicBrainzOverlaySyncPath,
  defaultMusicDoctorDatabasePath,
  cacheSettings,
  loadCachedSettings,
  normalizeSettings,
  settingsStorageKey,
} from "./backend/normalization";
import type {
  AppSettings,
  AiCompileRequest,
  AiCompiledQuery,
  AiConnectionTest,
  AiCurrentViewAnswer,
  AiCurrentViewQuestion,
  AiKeyStatus,
  AiLibraryAnalysis,
  AiLibraryAnalysisRequest,
  AiMusicResearchAnswer,
  AiMusicResearchRequest,
  AiMarkdownExportRequest,
  AiSnapshot,
  AiSnapshotKind,
  AiPlaylist,
  AiPlaylistBuildRequest,
  ExternalDiscoveryEntity,
  ExternalDiscoveryItem,
  ExternalDiscoveryResponse,
  ExportPlaylistRequest,
  SaveExternalDiscoveryRequest,
  SavePlaylistRequest,
  SavedExternalDiscovery,
  AddWishListItemRequest,
  AddWishListMusicBrainzCandidateResponse,
  DeemixAlbumDownloadProgress,
  DeemixAlbumDownloadPreflight,
  DeemixAlbumDownloadPreflightRequest,
  DeemixAlbumDownloadRequest,
  DeemixAlbumDownloadSummary,
  DeemixAlbumSearchRequest,
  DeemixAlbumSearchResponse,
  DeemixConnectionTest,
  DeemixPublicApiStatus,
  SoulseekAlbumSearchRequest,
  SoulseekAlbumSearchResponse,
  SoulseekConnectionBootstrap,
  SoulseekConnectionProfile,
  SoulseekConnectionSnapshot,
  SoulseekLocalShares,
  SoulseekReleaseDownloadRequest,
  SoulseekSearchEvent,
  SoulseekSearchResult,
  SoulseekTransfer,
  SoulseekTransferQueue,
  SoulseekUploadQueue,
  SaveUsenetProfileRequest,
  UsenetBootstrap,
  UsenetConnectionTest,
  UsenetDownloadRequest,
  UsenetSearchRequest,
  UsenetSearchResponse,
  UsenetTransferQueue,
  DiscogsConnectionTest,
  DiscogsCredentialStatus,
  SaveDiscogsCredentialsRequest,
  LastFmArtistImageRefreshSummary,
  TrackSinglesStatus,
  LastFmAlbumPopularity,
  LastFmRelatedAlbums,
  LastFmArtistPopularity,
  LastFmArtistSimilarity,
  ArtistBiography,
  AlbumReview,
  LastFmConnectionTest,
  LastFmCredentialStatus,
  SaveLastFmApiKeyRequest,
  LibraryCompletionCandidate,
  LibraryCompletionArtistCandidate,
  LibraryCompletionArtistDecision,
  LibraryCompletionArtistResponse,
  LibraryCompletionArtistVerificationStatus,
  LibraryCompletionArtistRequest,
  LibraryCompletionCoverEnrichment,
  LibraryCompletionDecision,
  LibraryCompletionRequest,
  LibraryCompletionResponse,
  LibraryCompletionVerificationStatus,
  SetLibraryCompletionVerificationStateRequest,
  SetLibraryCompletionDecisionRequest,
  SetLibraryCompletionArtistDecisionRequest,
  SetLibraryCompletionArtistVerificationStateRequest,
  StartLibraryCompletionVerificationRequest,
  StartLibraryCompletionArtistVerificationRequest,
  ConfirmLibraryCompletionArtistMatchRequest,
  DeemixCredentialStatus,
  WishListItem,
  WishListArtistAlbumSummary,
  WishListArtistAlbumDiscoveryResponse,
  WishListResponse,
  WishListMusicBrainzCandidate,
  WishListMusicBrainzSearchRequest,
  WishListMusicBrainzSearchResponse,
  SavedPlaylist,
  SetPlaylistAutomationRequest,
  SmartPlaylistRefreshResult,
  SaveAiSnapshotRequest,
  ArtistListRequest,
  ArtistChartRequest,
  ArtistChartResponse,
  ArtistListResponse,
  ArtistTrackHighlights,
  ArtistTrackChartHistory,
  ArtistSummary,
  ArtistTimelineAlbum,
  ArtistTimelineArtist,
  ArtistTimelineRequest,
  ArtistTimelineResponse,
  AlbumDebutTimelineAlbum,
  AlbumDebutTimelineResponse,
  TrackDebutTimelineResponse,
  TrackDebutTimelineTrack,
  TimelineChartSource,
  BillboardImportSummary,
  BillboardSinglesImportSummary,
  VgListaImportSummary,
  OfficialUkImportSummary,
  TiISkuddetImportSummary,
  NorsktoppenImportSummary,
  BrowseFilters,
  BrowseRequest,
  BrowseResponse,
  BrowseRow,
  CoverImportProgress,
  CoverImportRequest,
  CoverImportSummary,
  DatabaseBackup,
  DatabaseRestoreSummary,
  DiscoveryAnniversaryStory,
  DiscoveryChartSnapshot,
  DiscoveryChartSnapshotRequest,
  DiscoveryCompletionSnapshot,
  DiscoveryCompletionSnapshotRequest,
  DiscoveryDeepCutSnapshot,
  DiscoveryDeepCutSnapshotRequest,
  DiscoveryMixerRequest,
  DiscoveryMixerResponse,
  DiscoveryMixerSeedOption,
  DiscoveryMixerSeedSearchRequest,
  DiscoveryRecommendationSnapshot,
  DiscoveryRecommendationSnapshotRequest,
  DiscoveryDailyEditionSnapshotResponse,
  DiscoverySourceHealthResponse,
  DiscoveryResponse,
  DiscoveryShelfExplorerRequest,
  DiscoveryShelfExplorerResponse,
  ExportResult,
  ImportProgress,
  ImportPreview,
  ImportRun,
  ImportSummary,
  LibraryStatus,
  LibraryUpdate,
  LibraryUpdateArtistResponse,
  LibraryUpdateArtistSummary,
  LibraryUpdateRequest,
  LibraryUpdateResponse,
  SavedChart,
  SavedSearch,
  ChartConfig,
  GenreProgressRequest,
  GenreProgressStats,
  StatisticsResponse,
  YearProgressRequest,
  YearProgressStats,
  GenreListRequest,
  GenreListResponse,
  GenreSummary,
  GenreTimelineRequest,
  GenreTimelineResponse,
  MusicToolFixRequest,
  MusicToolFixDiff,
  MusicToolFixHistoryEntry,
  MusicToolFixSummary,
  MusicToolIssueRequest,
  MusicToolIssueResponse,
  MusicToolIssueRow,
  MusicToolProgress,
  MusicToolSummary,
  MusicToolUndoSummary,
  MusicBrainzArtistDiscographyResponse,
  MusicBrainzArtistExportRequest,
  MusicBrainzArtistInfoImportProgress,
  MusicBrainzArtistInfoImportRequest,
  MusicBrainzArtistInfoImportSummary,
  MusicBrainzArtistInfoPreview,
  MusicBrainzArtistInfoPreviewRow,
  MusicBrainzArtistInfoStatus,
  MusicDoctorStatus,
  MusicDoctorSyncResult,
  MusicBrainzArtistOriginCountryUpdate,
  MusicBrainzArtistRefreshResult,
  MusicBrainzArtistReleaseRow,
  MusicBrainzCacheStatus,
  MusicBrainzOriginCountryImportRequest,
  MusicBrainzOriginCountryImportProgress,
  MusicBrainzOriginCountryImportSummary,
  MusicBrainzOriginCountryPreview,
  MusicBrainzOriginCountryPreviewRow,
  MusicBrainzOriginCountryStatus,
  MusicBrainzOverlaySyncLogEntry,
  MusicBrainzOverlaySyncResult,
  MusicMapLocationDetails,
  MusicMapRefreshSummary,
  MusicMapResponse,
  PerformanceProbeResponse
} from "./types";

let mockSavedPlaylists: SavedPlaylist[] = [];

const emptyPlaylistAutomation = (): SavedPlaylist["automation"] => ({
  smart: false,
  lastEvaluatedAt: null,
  lastError: null,
  desiredCount: 0,
});

let mockSavedExternalDiscoveries: SavedExternalDiscovery[] = [];
let mockWishListItems: WishListItem[] = [
  {
    id: 1,
    entity: "album",
    title: "Release",
    artist: "Pet Shop Boys",
    year: 2002,
    musicbrainzId: "3d5ca740-5f1b-3b6c-87f3-88a7fca8bcea",
    musicbrainzUrl:
      "https://musicbrainz.org/release-group/3d5ca740-5f1b-3b6c-87f3-88a7fca8bcea",
    source: "Preview",
    createdAt: "2026-07-26T12:00:00Z",
    downloadedDeezerAlbumId: null,
    downloadedPath: null,
    downloadedAt: null,
    artistAlbumSummary: null,
  },
  {
    id: 2,
    entity: "artist",
    title: "Pet Shop Boys",
    artist: "",
    year: null,
    musicbrainzId: "056e4f3e-d505-4dad-8ec1-d04f521cbb56",
    musicbrainzUrl:
      "https://musicbrainz.org/artist/056e4f3e-d505-4dad-8ec1-d04f521cbb56",
    source: "Preview",
    createdAt: "2026-07-26T11:00:00Z",
    downloadedDeezerAlbumId: null,
    downloadedPath: null,
    downloadedAt: null,
    artistAlbumSummary: {
      officialAlbumCount: 4,
      ownedAlbumCount: 2,
      missingAlbumCount: 2,
      missingAlbums: [
        {
          releaseGroupId: "00000000-0000-4000-8000-000000000001",
          title: "Please",
          year: 1986,
          musicbrainzUrl:
            "https://musicbrainz.org/release-group/00000000-0000-4000-8000-000000000001",
        },
        {
          releaseGroupId: "00000000-0000-4000-8000-000000000003",
          title: "Behaviour",
          year: 1990,
          musicbrainzUrl:
            "https://musicbrainz.org/release-group/00000000-0000-4000-8000-000000000003",
        },
      ],
      updatedAt: "2026-07-27T10:00:00Z",
    },
  },
];
const mockLibraryCompletionProviderDefaults = {
  coverStatus: null,
  coverProvider: null,
  coverMessage: null,
  coverCheckedAt: null,
  verificationProvider: null,
  musicbrainzVerificationStatus: null,
  musicbrainzVerificationMessage: null,
  discogsVerificationStatus: null,
  discogsVerificationMessage: null,
  discogsMasterId: null,
  discogsUrl: null,
} as const;
const mockLibraryCompletionCandidates: LibraryCompletionCandidate[] = [
  {
    ...mockLibraryCompletionProviderDefaults,
    id: "massive attack\u001fmezzanine",
    artist: "Massive Attack",
    title: "Mezzanine",
    chartYear: 1998,
    confidence: "best",
    status: "candidate",
    wishListItemId: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    coverUrl: mockTimelineCoverUrls[5],
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    evidence: [
      {
        source: "officialUk",
        label: "Official UK Albums",
        bestRank: 31,
        firstYear: 1998,
        lastYear: 1998,
        appearances: 12,
      },
      {
        source: "vgLista",
        label: "VG Lista",
        bestRank: 31,
        firstYear: 1998,
        lastYear: 1998,
        appearances: 8,
      },
    ],
  },
  {
    ...mockLibraryCompletionProviderDefaults,
    id: "rem\u001fautomatic for the people",
    artist: "R.E.M.",
    title: "Automatic for the People",
    chartYear: 1992,
    confidence: "best",
    status: "candidate",
    wishListItemId: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    coverUrl: null,
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    evidence: [
      {
        source: "billboard",
        label: "Billboard 200",
        bestRank: 38,
        firstYear: 1992,
        lastYear: 1992,
        appearances: 1,
      },
    ],
  },
  {
    ...mockLibraryCompletionProviderDefaults,
    id: "the chemical brothers\u001fdig your own hole",
    artist: "The Chemical Brothers",
    title: "Dig Your Own Hole",
    chartYear: 1997,
    confidence: "best",
    status: "candidate",
    wishListItemId: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    coverUrl: mockTimelineCoverUrls[2],
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    evidence: [
      {
        source: "officialUk",
        label: "Official UK Albums",
        bestRank: 21,
        firstYear: 1997,
        lastYear: 1997,
        appearances: 9,
      },
    ],
  },
  {
    ...mockLibraryCompletionProviderDefaults,
    id: "portishead\u001fportishead",
    artist: "Portishead",
    title: "Portishead",
    chartYear: 1997,
    confidence: "good",
    status: "candidate",
    wishListItemId: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    coverUrl: mockTimelineCoverUrls[1],
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    evidence: [
      {
        source: "vgLista",
        label: "VG Lista",
        bestRank: 46,
        firstYear: 1997,
        lastYear: 1997,
        appearances: 6,
      },
    ],
  },
  {
    ...mockLibraryCompletionProviderDefaults,
    id: "air\u001fmoon safari",
    artist: "Air",
    title: "Moon Safari",
    chartYear: 1998,
    confidence: "good",
    status: "candidate",
    wishListItemId: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    coverUrl: mockTimelineCoverUrls[3],
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    evidence: [
      {
        source: "officialUk",
        label: "Official UK Albums",
        bestRank: 15,
        firstYear: 1998,
        lastYear: 1998,
        appearances: 3,
      },
    ],
  },
  {
    ...mockLibraryCompletionProviderDefaults,
    id: "radiohead\u001fthe bends",
    artist: "Radiohead",
    title: "The Bends",
    chartYear: 1995,
    confidence: "needsReview",
    status: "needsReview",
    wishListItemId: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    coverUrl: mockTimelineCoverUrls[4],
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    evidence: [
      {
        source: "billboard",
        label: "Billboard 200",
        bestRank: 88,
        firstYear: 1995,
        lastYear: 1996,
        appearances: 2,
      },
    ],
  },
];
const mockLibraryCompletionAtlasRows: Array<[
  LibraryCompletionResponse["atlas"][number]["source"],
  string,
  number[],
  number[],
]> = [
  ["billboard", "Billboard 200", [1960, 1970, 1980, 1990, 2000, 2010, 2020], [12, 28, 41, 72, 81, 89, 94]],
  ["officialUk", "Official UK Albums", [1960, 1970, 1980, 1990, 2000, 2010, 2020], [18, 34, 38, 64, 76, 86, 93]],
  ["vgLista", "VG Lista", [1960, 1970, 1980, 1990, 2000, 2010, 2020], [8, 21, 27, 53, 68, 80, 91]],
];
const mockLibraryCompletionAtlas = mockLibraryCompletionAtlasRows.flatMap(
  ([source, label, decades, ownedPercents]) =>
  (decades as number[]).map((decade, index) => {
    const total = decade === 1980 && source === "officialUk" ? 418 : 240 + index * 24;
    const owned = Math.round(total * (ownedPercents as number[])[index] / 100);
    const needsReview = Math.max(4, Math.round(total * 0.15));
    const wanted = Math.max(2, Math.round(total * 0.04));
    const verified = Math.max(1, Math.round(total * 0.03));
    const previewCohort = source === "officialUk" && decade === 1990;
    const candidates = previewCohort
      ? 3
      : Math.max(0, total - owned - needsReview - wanted - verified - Math.max(1, Math.round(total * 0.03)));
    const excluded = Math.max(1, total - owned - needsReview - wanted - verified - candidates);
    return {
      source,
      label,
      decade,
      owned,
      candidates,
      verified,
      wanted,
      needsReview,
      excluded,
      total,
    };
  }),
) satisfies LibraryCompletionResponse["atlas"];
const mockLibraryCompletionDecisions = new Map<
  string,
  LibraryCompletionDecision
>();
const mockLibraryCompletionVerifications = new Map<
  string,
  LibraryCompletionVerificationStatus["recentItems"][number]
>();
const mockLibraryCompletionCovers = new Map<
  string,
  LibraryCompletionCoverEnrichment & { dataUrl: string | null }
>();
let mockLibraryCompletionVerificationStatus: LibraryCompletionVerificationStatus = {
  batch: null,
  recentItems: [],
};
let mockLibraryCompletionVerificationSequence = 1;
const mockLibraryCompletionArtistCandidates: LibraryCompletionArtistCandidate[] = [
  {
    id: "talk talk",
    artist: "Talk Talk",
    firstChartYear: 1982,
    confidence: "best",
    status: "candidate",
    wishListItemId: null,
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    musicbrainzVerificationStatus: null,
    musicbrainzVerificationMessage: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    officialAlbumCount: 0,
    discogsVerificationStatus: null,
    discogsVerificationMessage: null,
    discogsMasterId: null,
    discogsUrl: null,
    discogsStudioAlbumTitle: null,
    evidence: [
      { source: "officialUk", chartKind: "albums", label: "Official UK Albums", bestRank: 3, firstYear: 1984, lastYear: 1991, appearances: 42 },
      { source: "officialUk", chartKind: "singles", label: "Official UK Singles", bestRank: 13, firstYear: 1982, lastYear: 1991, appearances: 68 },
      { source: "vgLista", chartKind: "albums", label: "VG Lista Albums", bestRank: 9, firstYear: 1984, lastYear: 1988, appearances: 14 },
    ],
  },
  {
    id: "grace jones",
    artist: "Grace Jones",
    firstChartYear: 1977,
    confidence: "best",
    status: "candidate",
    wishListItemId: null,
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    musicbrainzVerificationStatus: null,
    musicbrainzVerificationMessage: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    officialAlbumCount: 0,
    discogsVerificationStatus: null,
    discogsVerificationMessage: null,
    discogsMasterId: null,
    discogsUrl: null,
    discogsStudioAlbumTitle: null,
    evidence: [
      { source: "billboard", chartKind: "albums", label: "Billboard 200", bestRank: 52, firstYear: 1981, lastYear: 1986, appearances: 18 },
      { source: "officialUk", chartKind: "singles", label: "Official UK Singles", bestRank: 12, firstYear: 1977, lastYear: 1993, appearances: 51 },
    ],
  },
  {
    id: "the blue nile",
    artist: "The Blue Nile",
    firstChartYear: 1984,
    confidence: "good",
    status: "candidate",
    wishListItemId: null,
    verificationStatus: "unverified",
    verificationMessage: null,
    verificationCheckedAt: null,
    musicbrainzVerificationStatus: null,
    musicbrainzVerificationMessage: null,
    musicbrainzId: null,
    musicbrainzUrl: null,
    officialAlbumCount: 0,
    discogsVerificationStatus: null,
    discogsVerificationMessage: null,
    discogsMasterId: null,
    discogsUrl: null,
    discogsStudioAlbumTitle: null,
    evidence: [
      { source: "officialUk", chartKind: "albums", label: "Official UK Albums", bestRank: 10, firstYear: 1984, lastYear: 2004, appearances: 22 },
    ],
  },
];
const mockLibraryCompletionArtistVerifications = new Map<
  string,
  LibraryCompletionArtistCandidate
>();
const mockLibraryCompletionArtistDecisions = new Map<
  string,
  LibraryCompletionArtistDecision
>();
let mockLibraryCompletionArtistVerificationStatus: LibraryCompletionArtistVerificationStatus = {
  batch: null,
  recentItems: [],
};
let mockLibraryCompletionArtistVerificationSequence = 1;
const mockDeemixDownloads = new Map<
  string,
  { destinationPath: string; downloadedAt: string }
>();
let mockPreparedImport: ImportPreview | null = null;
let mockImportCancellationRequested = false;
const mockImportProgressHandlers = new Set<(progress: ImportProgress) => void>();
const mockDeemixDownloadProgressHandlers = new Set<
  (progress: DeemixAlbumDownloadProgress) => void
>();
let mockMusicToolFixHistory: MusicToolFixHistoryEntry[] = [];
let mockMusicToolFixSequence = 1;
const mockMusicToolFixSnapshots = new Map<
  number,
  { issues: MusicToolIssueRow[]; diffs: MusicToolFixDiff[] }
>();
const mockMusicToolSourceWarning =
  "This repair changes only the app-local SQLite library. MusicBee TSV rows and audio tags remain unchanged, so re-importing the same source can restore the original spacing.";

function emitMockImportProgress(progress: ImportProgress) {
  for (const handler of mockImportProgressHandlers) {
    handler(progress);
  }
}

type RawExportResult = Omit<ExportResult, "pathCopied">;

export async function copyTextToClipboard(value: string): Promise<boolean> {
  if (!value) return false;
  try {
    if (isTauriRuntime()) {
      await writeText(value);
    } else if (typeof navigator !== "undefined" && navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(value);
    } else {
      return false;
    }
    return true;
  } catch {
    return false;
  }
}

async function finalizeExport(result: RawExportResult): Promise<ExportResult> {
  return {
    ...result,
    pathCopied: await copyTextToClipboard(result.path),
  };
}

export async function openExternalUrl(url: string): Promise<void> {
  const normalizedUrl = normalizeAllowedExternalUrl(url);

  if (!isTauriRuntime()) {
    window.open(normalizedUrl, "_blank", "noopener,noreferrer");
    return;
  }

  await openUrl(normalizedUrl);
}

export async function openResearchSourceUrl(url: string): Promise<void> {
  let parsedUrl: URL;
  try {
    parsedUrl = new URL(url);
  } catch {
    throw new Error("Invalid research source URL.");
  }

  if (parsedUrl.protocol !== "https:") {
    throw new Error("Research sources must use HTTPS.");
  }

  const normalizedUrl = parsedUrl.toString();
  if (!isTauriRuntime()) {
    window.open(normalizedUrl, "_blank", "noopener,noreferrer");
    return;
  }

  await openUrl(normalizedUrl);
}

export async function getLibraryStatus(): Promise<LibraryStatus> {
  if (!isTauriRuntime()) {
    return mockStatus;
  }

  return commands.getLibraryStatus();
}

export async function runPerformanceProbe(): Promise<PerformanceProbeResponse> {
  if (!isTauriRuntime()) {
    const operations = [
      [
        "search-albums-default",
        "Album search default page",
        "Search",
        18,
        mockRows.length,
        "Default album page, sorted by album.",
      ],
      [
        "search-albums-sampled-text",
        "Album search sampled text",
        "Search",
        23,
        1,
        "Sampled album text: Actually",
      ],
      [
        "search-tracks-sampled-text",
        "Track search sampled text",
        "Search",
        27,
        1,
        "Sampled track text: What Have I Done to Deserve This?",
      ],
      [
        "chart-album-score",
        "Chart-style album score ranking",
        "Charts",
        31,
        1,
        "Fully rated albums sorted by Album Score.",
      ],
      [
        "tools-missing-covers",
        "Music Tool missing covers",
        "Tools",
        34,
        1,
        "Albums without imported cover records.",
      ],
      [
        "tools-whitespace",
        "Music Tool whitespace anomalies",
        "Tools",
        12,
        1,
        "Repeated whitespace validator.",
      ],
      [
        "statistics-dashboard",
        "Statistics dashboard payload",
        "Statistics",
        44,
        mockRows.length,
        "Mock dashboard summary.",
      ],
      [
        "discovery-dashboard",
        "Discovery dashboard payload",
        "Discovery",
        39,
        12,
        "Mock discovery summary.",
      ],
    ] as const;

    return {
      generatedAt: new Date().toISOString(),
      databasePath: mockStatus.dbPath,
      trackCount: mockStatus.trackCount,
      albumCount: mockStatus.albumCount,
      totalDurationMs: operations.reduce(
        (sum, operation) => sum + operation[3],
        0,
      ),
      slowestOperationMs: Math.max(
        ...operations.map((operation) => operation[3]),
      ),
      operations: operations.map(
        ([id, label, category, durationMs, rowCount, detail]) => ({
          id,
          label,
          category,
          status: "ok",
          durationMs,
          totalCount: rowCount,
          rowCount,
          detail,
          errorMessage: null,
        }),
      ),
    } satisfies PerformanceProbeResponse;
  }

  return commands.runPerformanceProbe();
}

export async function listImportRuns(limit: number): Promise<ImportRun[]> {
  if (!isTauriRuntime()) {
    return mockImportRuns.slice(0, limit) satisfies ImportRun[];
  }

  return commands.listImportRuns(limit);
}

const mockLibraryUpdates: LibraryUpdate[] = [
  {
    id: 11,
    importRunId: 125,
    createdAt: "2026-07-31T10:03:00.000Z",
    changeKind: "new",
    category: "album",
    albumId: "mb:thorleifs",
    albumArtistDisplay: "Thorleifs",
    album: "Thorleifs",
    year: 2026,
    field: null,
    fieldLabel: null,
    previousValue: null,
    currentValue: null,
    changeCount: 11,
    description: "New album",
    sourceKind: "library_import",
    sourceLabel: "Library import #125",
    sourcePath: "musicbee-library.tsv",
  },
  {
    id: 10,
    importRunId: 125,
    createdAt: "2026-07-31T10:02:00.000Z",
    changeKind: "changed",
    category: "ratings",
    albumId: "mb:def-leppard",
    albumArtistDisplay: "Def Leppard",
    album: "Hysteria",
    year: 1987,
    field: "rated_tracks",
    fieldLabel: "Track ratings",
    previousValue: "0",
    currentValue: "27",
    changeCount: 27,
    description: "27 track ratings added",
    sourceKind: "library_import",
    sourceLabel: "Library import #125",
    sourcePath: "musicbee-library.tsv",
  },
  {
    id: 9,
    importRunId: 125,
    createdAt: "2026-07-31T10:01:00.000Z",
    changeKind: "new",
    category: "album",
    albumId: "mb:bon-jovi",
    albumArtistDisplay: "Bon Jovi",
    album: "Forever",
    year: 2024,
    field: null,
    fieldLabel: null,
    previousValue: null,
    currentValue: null,
    changeCount: 12,
    description: "New album",
    sourceKind: "library_import",
    sourceLabel: "Library import #125",
    sourcePath: "musicbee-library.tsv",
  },
  ...[10, 12, 12].map((trackCount, index) => ({
    id: 8 - index,
    importRunId: 125,
    createdAt: "2026-07-31T10:00:00.000Z",
    changeKind: "removed" as const,
    category: "album",
    albumId: `mb:hans-zimmer-${index + 1}`,
    albumArtistDisplay: "Hans Zimmer",
    album: `Score ${index + 1}`,
    year: 2001 + index,
    field: null,
    fieldLabel: null,
    previousValue: null,
    currentValue: null,
    changeCount: trackCount,
    description: "Removed album",
    sourceKind: "library_import",
    sourceLabel: "Library import #125",
    sourcePath: "musicbee-library.tsv",
  })),
  {
    id: 5,
    importRunId: 124,
    createdAt: "2026-07-30T10:42:00.000Z",
    changeKind: "changed",
    category: "metadata",
    albumId: "mb:head-east",
    albumArtistDisplay: "Head East",
    album: "Gettin' Lucky",
    year: 1977,
    field: "canonical_genre",
    fieldLabel: "Genre",
    previousValue: "Pop Rock",
    currentValue: "AOR",
    changeCount: null,
    description: "Genre changed from Pop Rock to AOR",
    sourceKind: "library_import",
    sourceLabel: "Library import #124",
    sourcePath: "musicbee-library.tsv",
  },
  {
    id: 4,
    importRunId: 124,
    createdAt: "2026-07-30T10:37:00.000Z",
    changeKind: "new",
    category: "album",
    albumId: "mb:pepsi-shirlie",
    albumArtistDisplay: "Pepsi & Shirlie",
    album: "All Right Now",
    year: 1987,
    field: null,
    fieldLabel: null,
    previousValue: null,
    currentValue: null,
    changeCount: null,
    description: "New album",
    sourceKind: "library_import",
    sourceLabel: "Library import #124",
    sourcePath: "musicbee-library.tsv",
  },
  {
    id: 3,
    importRunId: 124,
    createdAt: "2026-07-30T10:31:00.000Z",
    changeKind: "changed",
    category: "ratings",
    albumId: "mb:michael-stanley-band",
    albumArtistDisplay: "Michael Stanley Band",
    album: "Ladies' Choice",
    year: 1976,
    field: "rated_tracks",
    fieldLabel: "Track ratings",
    previousValue: "3",
    currentValue: "8",
    changeCount: 5,
    description: "5 track ratings added",
    sourceKind: "library_import",
    sourceLabel: "Library import #124",
    sourcePath: "musicbee-library.tsv",
  },
  {
    id: 2,
    importRunId: 124,
    createdAt: "2026-07-30T10:18:00.000Z",
    changeKind: "removed",
    category: "album",
    albumId: "mb:django-reinhardt",
    albumArtistDisplay: "Django Reinhardt",
    album: "The Great Artistry Of Django Reinhardt",
    year: 1954,
    field: null,
    fieldLabel: null,
    previousValue: null,
    currentValue: null,
    changeCount: null,
    description: "Removed album",
    sourceKind: "library_import",
    sourceLabel: "Library import #124",
    sourcePath: "musicbee-library.tsv",
  },
  {
    id: 1,
    importRunId: 124,
    createdAt: "2026-07-30T09:52:00.000Z",
    changeKind: "changed",
    category: "metadata",
    albumId: "mb:charlie",
    albumArtistDisplay: "Charlie",
    album: "No Second Chance",
    year: 1977,
    field: "year",
    fieldLabel: "Year",
    previousValue: "1976",
    currentValue: "1977",
    changeCount: null,
    description: "Year changed from 1976 to 1977",
    sourceKind: "library_import",
    sourceLabel: "Library import #124",
    sourcePath: "musicbee-library.tsv",
  },
];

export async function listLibraryUpdates(request: LibraryUpdateRequest): Promise<LibraryUpdateResponse> {
  if (!isTauriRuntime()) {
    const normalizedQuery = request.query.trim().toLocaleLowerCase();
    const matchingContext = mockLibraryUpdates.filter((update) => {
      const searchable = [
        update.albumArtistDisplay,
        update.album,
        update.fieldLabel,
        update.previousValue,
        update.currentValue,
        update.description,
        update.sourceLabel,
      ]
        .filter(Boolean)
        .join(" ")
        .toLocaleLowerCase();
      const matchesQuery =
        normalizedQuery.length === 0 || searchable.includes(normalizedQuery);
      const matchesDate =
        request.dateFrom == null || update.createdAt >= request.dateFrom;
      return matchesQuery && matchesDate;
    });
    const filtered = request.changeKind
      ? matchingContext.filter(
          (update) => update.changeKind === request.changeKind,
        )
      : matchingContext;
    return {
      rows: filtered.slice(request.offset, request.offset + request.limit),
      total: filtered.length,
      summary: {
        all: matchingContext.length,
        new: matchingContext.filter((update) => update.changeKind === "new")
          .length,
        changed: matchingContext.filter(
          (update) => update.changeKind === "changed",
        ).length,
        removed: matchingContext.filter(
          (update) => update.changeKind === "removed",
        ).length,
      },
      limit: request.limit,
      offset: request.offset,
    } satisfies LibraryUpdateResponse;
  }

  return commands.listLibraryUpdates(request);
}

const mockNewArtistKeys = new Set([normalizeArtistKey("Thorleifs")]);

function mockArtistUpdateSummary(
  updates: LibraryUpdate[],
): LibraryUpdateArtistSummary[] {
  const artists = new Map<string, LibraryUpdateArtistSummary>();
  for (const update of updates) {
    const artistName = update.albumArtistDisplay?.trim() || "Unknown artist";
    const artistKey = normalizeArtistKey(artistName) || "unknown";
    const current = artists.get(artistKey) ?? {
      artistKey,
      artistName,
      totalChanges: 0,
      tracksAdded: 0,
      tracksRemoved: 0,
      otherChanges: 0,
      albumsAdded: 0,
      albumsDeleted: 0,
      lastUpdatedAt: update.createdAt,
    };
    const changeCount = Math.max(update.changeCount ?? 0, 0);
    const previousCount = Number(update.previousValue ?? 0);
    const currentCount = Number(update.currentValue ?? 0);
    if (update.category === "album" && update.changeKind === "new") {
      current.tracksAdded += changeCount;
      current.albumsAdded += 1;
    } else if (
      update.category === "album" &&
      update.changeKind === "removed"
    ) {
      current.tracksRemoved += changeCount;
      current.albumsDeleted += 1;
    } else if (
      update.category === "tracks" &&
      update.changeKind === "changed" &&
      currentCount > previousCount
    ) {
      current.tracksAdded += changeCount;
    } else if (
      update.category === "tracks" &&
      update.changeKind === "changed" &&
      currentCount < previousCount
    ) {
      current.tracksRemoved += changeCount;
    } else {
      current.otherChanges +=
        update.category === "ratings" ? Math.max(changeCount, 1) : 1;
    }
    current.totalChanges =
      current.tracksAdded + current.tracksRemoved + current.otherChanges;
    if (update.createdAt > current.lastUpdatedAt) {
      current.lastUpdatedAt = update.createdAt;
      current.artistName = artistName;
    }
    artists.set(artistKey, current);
  }
  return [...artists.values()].sort(
    (left, right) =>
      right.totalChanges - left.totalChanges ||
      right.lastUpdatedAt.localeCompare(left.lastUpdatedAt) ||
      left.artistName.localeCompare(right.artistName),
  );
}

export async function listLibraryUpdateArtists(
  request: LibraryUpdateRequest,
): Promise<LibraryUpdateArtistResponse> {
  if (!isTauriRuntime()) {
    const normalizedQuery = request.query.trim().toLocaleLowerCase();
    const matchingContext = mockLibraryUpdates.filter((update) => {
      const searchable = [
        update.albumArtistDisplay,
        update.album,
        update.fieldLabel,
        update.previousValue,
        update.currentValue,
        update.description,
        update.sourceLabel,
      ]
        .filter(Boolean)
        .join(" ")
        .toLocaleLowerCase();
      return (
        (normalizedQuery.length === 0 || searchable.includes(normalizedQuery)) &&
        (request.dateFrom == null || update.createdAt >= request.dateFrom)
      );
    });
    const filtered = request.changeKind
      ? matchingContext.filter(
          (update) => update.changeKind === request.changeKind,
        )
      : matchingContext;
    const artistRows = mockArtistUpdateSummary(filtered);
    const newArtists =
      request.changeKind != null && request.changeKind !== "new"
        ? []
        : mockLibraryUpdates
            .filter(
              (update) =>
                update.category === "album" &&
                update.changeKind === "new" &&
                mockNewArtistKeys.has(
                  normalizeArtistKey(update.albumArtistDisplay ?? ""),
                ) &&
                (normalizedQuery.length === 0 ||
                  update.albumArtistDisplay
                    ?.toLocaleLowerCase()
                    .includes(normalizedQuery)) &&
                (request.dateFrom == null || update.createdAt >= request.dateFrom),
            )
            .map((update) => ({
              artistKey: normalizeArtistKey(update.albumArtistDisplay ?? ""),
              artistName: update.albumArtistDisplay ?? "Unknown artist",
              addedAt: update.createdAt,
            }));
    return {
      rows: artistRows.slice(request.offset, request.offset + request.limit),
      newArtists,
      total: artistRows.length,
      summary: {
        all: matchingContext.length,
        new: matchingContext.filter((update) => update.changeKind === "new")
          .length,
        changed: matchingContext.filter(
          (update) => update.changeKind === "changed",
        ).length,
        removed: matchingContext.filter(
          (update) => update.changeKind === "removed",
        ).length,
      },
      limit: request.limit,
      offset: request.offset,
    } satisfies LibraryUpdateArtistResponse;
  }

  return commands.listLibraryUpdateArtists(request);
}

export async function listDatabaseBackups(): Promise<DatabaseBackup[]> {
  if (!isTauriRuntime()) {
    return mockDatabaseBackups satisfies DatabaseBackup[];
  }

  return commands.listDatabaseBackups();
}

export async function restoreDatabaseBackup(backupPath: string): Promise<DatabaseRestoreSummary> {
  if (!isTauriRuntime()) {
    throw new Error(
      "Start restore from the Tauri desktop app to access local SQLite backups.",
    );
  }

  return commands.restoreDatabaseBackup(backupPath);
}

export async function getStatistics(): Promise<StatisticsResponse> {
  if (!isTauriRuntime()) {
    return mockStatistics;
  }

  return commands.getStatistics();
}

function mockAlbumDebutTimeline(
  requestedYear: number | null,
): AlbumDebutTimelineResponse {
  const previewYears = [
    1960, 1964, 1969, 1973, 1978, 1982, 1986, 1989, 1993, 1998, 2002,
    2008, 2013, 2018, 2024,
  ];
  const previewTitles = [
    "Afterimage",
    "Night Geometry",
    "Still Water",
    "Pale Orbit",
    "The Red Door",
    "Contour Lines",
  ];
  const previewArtists = [
    "Glass Harbour",
    "Northern Static",
    "Velvet Transit",
    "Low Meridian",
    "Sunday Cinema",
    "Parallel Forms",
  ];
  const datedAlbums = previewYears.flatMap((year, yearIndex) => {
    const months =
      year === 1989
        ? [1, 2, 3, 4, 5, 6, 6, 6, 7, 7, 7, 8, 8, 8, 9, 10, 11, 12]
        : Array.from(
            { length: yearIndex % 3 === 0 ? 2 : 1 },
            (_, albumIndex) => ((yearIndex * 3 + albumIndex * 4) % 12) + 1,
          );
    return months.map((month, albumIndex) => {
      const sequence = yearIndex * 3 + albumIndex;
      const week = Math.min(
        53,
        Math.max(1, Math.round((month - 1) * 4.35 + 2 + (sequence % 3))),
      );
      const id = `timeline-preview-${year}-${albumIndex}`;
      return {
        id,
        albumId: id,
        album: `${previewTitles[sequence % previewTitles.length]}${
          year === 1989 ? ` ${albumIndex + 1}` : ""
        }`,
        albumArtistDisplay: previewArtists[sequence % previewArtists.length],
        canonicalGenre: ["Art Pop", "Synthpop", "Post-Punk", "Ambient"][
          sequence % 4
        ],
        year,
        albumScore: 6.7 + (sequence % 23) / 10,
        billboardRank: 7 + (sequence * 11) % 91,
        billboardYear: year,
        billboardDebutYear: year,
        billboardDebutMonth: month,
        billboardDebutWeek: week,
        billboardDebutWeekKey: `${year}-W${String(week).padStart(2, "0")}`,
        coverPath: mockTimelineCoverUrls[sequence % mockTimelineCoverUrls.length],
        coverMimeType: "image/webp",
      } satisfies AlbumDebutTimelineAlbum;
    });
  });
  const grouped = new Map<
    number,
    { albumCount: number; representativeAlbum: AlbumDebutTimelineAlbum }
  >();
  for (const album of datedAlbums) {
    const current = grouped.get(album.billboardDebutYear);
    if (!current) {
      grouped.set(album.billboardDebutYear, {
        albumCount: 1,
        representativeAlbum: album,
      });
      continue;
    }
    current.albumCount += 1;
    const currentScore = current.representativeAlbum.albumScore ?? -Infinity;
    if ((album.albumScore ?? -Infinity) > currentScore) {
      current.representativeAlbum = album;
    }
  }
  const years = [...grouped.entries()]
    .map(([year, value]) => ({ year, ...value }))
    .sort((left, right) => left.year - right.year);
  const selectedYear =
    requestedYear != null && grouped.has(requestedYear)
      ? requestedYear
      : (years.reduce<(typeof years)[number] | null>(
          (best, year) =>
            !best ||
            year.albumCount > best.albumCount ||
            (year.albumCount === best.albumCount && year.year > best.year)
              ? year
              : best,
          null,
        )?.year ?? null);
  return {
    years,
    selectedYear,
    albums: datedAlbums.filter(
      (album) => album.billboardDebutYear === selectedYear,
    ),
    datedAlbumCount: datedAlbums.length,
    undatedAlbumCount: 3,
  };
}

export async function getAlbumDebutTimeline(
  selectedYear: number | null = null,
  chartSource: TimelineChartSource = "billboard",
): Promise<AlbumDebutTimelineResponse> {
  if (!isTauriRuntime()) {
    return mockAlbumDebutTimeline(selectedYear);
  }

  return commands.getAlbumDebutTimeline(selectedYear, chartSource);
}

function mockIsoWeekStartDate(year: number, week: number) {
  const januaryFourth = new Date(Date.UTC(year, 0, 4));
  const januaryFourthIsoDay = januaryFourth.getUTCDay() || 7;
  januaryFourth.setUTCDate(
    januaryFourth.getUTCDate() - januaryFourthIsoDay + 1 + (week - 1) * 7,
  );
  return januaryFourth.toISOString().slice(0, 10);
}

function mockTrackDebutTimeline(
  requestedYear: number | null,
  chartSource: TimelineChartSource = "billboard",
): TrackDebutTimelineResponse {
  const useTiISkuddet = chartSource === "tiISkuddet";
  const useNorsktoppen = chartSource === "norsktoppen";
  const useOfficialUk = chartSource === "officialUk";
  const useVgLista = chartSource === "vgLista";
  const tracks = mockRows
    .filter(
      (row) =>
        row.trackId != null &&
        (useNorsktoppen
          ? row.norsktoppenDebutDate != null &&
            row.norsktoppenDebutYear != null &&
            row.norsktoppenDebutMonth != null &&
            row.norsktoppenDebutWeek != null &&
            row.norsktoppenDebutWeekKey != null
          : useTiISkuddet
          ? row.tiISkuddetDebutDate != null &&
            row.tiISkuddetDebutYear != null &&
            row.tiISkuddetDebutMonth != null &&
            row.tiISkuddetDebutWeek != null &&
            row.tiISkuddetDebutWeekKey != null
          : useOfficialUk
          ? row.officialUkDebutYear != null &&
            row.officialUkDebutMonth != null &&
            row.officialUkDebutWeek != null &&
            row.officialUkDebutWeekKey != null
          : useVgLista
          ? row.vgListaDebutYear != null &&
            row.vgListaDebutMonth != null &&
            row.vgListaDebutWeek != null &&
            row.vgListaDebutWeekKey != null
          : row.billboardSingleDebutDate != null &&
            row.billboardSingleDebutYear != null &&
            row.billboardSingleDebutMonth != null &&
            row.billboardSingleDebutWeek != null &&
            row.billboardSingleDebutWeekKey != null),
    )
    .map(
      (row) =>
        ({
          id: String(row.trackId),
          trackId: row.trackId!,
          albumId: row.albumId,
          title: row.title,
          displayArtist: row.displayArtist,
          album: row.album,
          albumArtistDisplay: row.albumArtistDisplay,
          canonicalGenre: row.canonicalGenre,
          year: row.year,
          normalizedRating: row.normalizedRating,
          love: row.love,
          billboardSingleRank: useNorsktoppen
            ? row.norsktoppenRank
            : useTiISkuddet
              ? row.tiISkuddetRank
              : useOfficialUk
                ? row.officialUkRank
                : useVgLista
                  ? row.vgListaRank
              : row.billboardSingleRank,
          billboardSingleYear: useNorsktoppen
            ? row.norsktoppenYear
            : useTiISkuddet
              ? row.tiISkuddetYear
              : useOfficialUk
                ? row.officialUkYear
                : useVgLista
                  ? row.vgListaYear
              : row.billboardSingleYear,
          billboardSingleDebutDate: useNorsktoppen
            ? row.norsktoppenDebutDate!
            : useTiISkuddet
              ? row.tiISkuddetDebutDate!
              : useOfficialUk
                ? mockIsoWeekStartDate(
                    row.officialUkDebutYear!,
                    row.officialUkDebutWeek!,
                  )
                : useVgLista
                  ? mockIsoWeekStartDate(
                      row.vgListaDebutYear!,
                      row.vgListaDebutWeek!,
                    )
              : row.billboardSingleDebutDate!,
          billboardSingleDebutYear: useNorsktoppen
            ? row.norsktoppenDebutYear!
            : useTiISkuddet
              ? row.tiISkuddetDebutYear!
              : useOfficialUk
                ? row.officialUkDebutYear!
                : useVgLista
                  ? row.vgListaDebutYear!
              : row.billboardSingleDebutYear!,
          billboardSingleDebutMonth: useNorsktoppen
            ? row.norsktoppenDebutMonth!
            : useTiISkuddet
              ? row.tiISkuddetDebutMonth!
              : useOfficialUk
                ? row.officialUkDebutMonth!
                : useVgLista
                  ? row.vgListaDebutMonth!
              : row.billboardSingleDebutMonth!,
          billboardSingleDebutWeek: useNorsktoppen
            ? row.norsktoppenDebutWeek!
            : useTiISkuddet
              ? row.tiISkuddetDebutWeek!
              : useOfficialUk
                ? row.officialUkDebutWeek!
                : useVgLista
                  ? row.vgListaDebutWeek!
              : row.billboardSingleDebutWeek!,
          billboardSingleDebutWeekKey: useNorsktoppen
            ? row.norsktoppenDebutWeekKey!
            : useTiISkuddet
              ? row.tiISkuddetDebutWeekKey!
              : useOfficialUk
                ? row.officialUkDebutWeekKey!
                : useVgLista
                  ? row.vgListaDebutWeekKey!
              : row.billboardSingleDebutWeekKey!,
          coverPath: row.coverPath,
          coverMimeType: row.coverMimeType,
        }) satisfies TrackDebutTimelineTrack,
    );
  const grouped = new Map<
    number,
    { trackCount: number; representativeTrack: TrackDebutTimelineTrack }
  >();
  for (const track of tracks) {
    const current = grouped.get(track.billboardSingleDebutYear);
    if (!current) {
      grouped.set(track.billboardSingleDebutYear, {
        trackCount: 1,
        representativeTrack: track,
      });
      continue;
    }
    current.trackCount += 1;
    if (
      (track.normalizedRating ?? -Infinity) >
      (current.representativeTrack.normalizedRating ?? -Infinity)
    ) {
      current.representativeTrack = track;
    }
  }
  const years = [...grouped.entries()]
    .map(([year, value]) => ({ year, ...value }))
    .sort((left, right) => left.year - right.year);
  const selectedYear =
    requestedYear != null && grouped.has(requestedYear)
      ? requestedYear
      : (years.reduce<(typeof years)[number] | null>(
          (best, year) =>
            !best ||
            year.trackCount > best.trackCount ||
            (year.trackCount === best.trackCount && year.year > best.year)
              ? year
              : best,
          null,
        )?.year ?? null);
  return {
    years,
    selectedYear,
    tracks: tracks.filter(
      (track) => track.billboardSingleDebutYear === selectedYear,
    ),
    datedTrackCount: tracks.length,
    undatedTrackCount: mockRows.filter((row) => row.trackId != null).length - tracks.length,
  };
}

export async function getTrackDebutTimeline(
  selectedYear: number | null = null,
  chartSource: TimelineChartSource = "billboard",
): Promise<TrackDebutTimelineResponse> {
  if (!isTauriRuntime()) {
    return mockTrackDebutTimeline(selectedYear, chartSource);
  }

  return commands.getTrackDebutTimeline(selectedYear, chartSource);
}

export async function getMusicMap(): Promise<MusicMapResponse> {
  if (!isTauriRuntime()) {
    return mockMusicMap;
  }

  return commands.getMusicMap();
}

export async function getMusicMapLocationDetails(locationKey: string): Promise<MusicMapLocationDetails> {
  if (!isTauriRuntime()) {
    return mockMusicMapDetails(locationKey);
  }

  return commands.getMusicMapLocationDetails(locationKey);
}

export async function refreshMusicMapLocations(): Promise<MusicMapRefreshSummary> {
  if (!isTauriRuntime()) {
    return mockMusicMapRefresh;
  }

  return commands.refreshMusicMapLocations();
}

export async function getYearProgress(request: YearProgressRequest): Promise<YearProgressStats[]> {
  if (!isTauriRuntime()) {
    const includedGenres = new Set(expandGenreFilterKeys(request.genres));
    const excludedGenres = new Set(
      expandGenreFilterKeys(request.excludedGenres),
    );
    const rowsByYear = new Map<
      number,
      YearProgressStats & { scoreTotal: number; scoredAlbumCount: number }
    >();

    mockRows.forEach((album) => {
      if (album.trackId != null || album.year == null) return;
      const genre = normalizeGenreKey(album.canonicalGenre);
      if (includedGenres.size > 0 && !includedGenres.has(genre)) return;
      if (excludedGenres.has(genre)) return;

      const existing = rowsByYear.get(album.year) ?? {
        year: album.year,
        albumCount: 0,
        ratedAlbumCount: 0,
        partialAlbumCount: 0,
        unratedAlbumCount: 0,
        trackCount: 0,
        totalSeconds: 0,
        lovedTracks: 0,
        averageAlbumScore: null,
        scoreTotal: 0,
        scoredAlbumCount: 0,
      };
      existing.albumCount += 1;
      existing.trackCount += album.totalTracks ?? 0;
      existing.totalSeconds += album.totalSeconds ?? 0;
      existing.lovedTracks += album.lovedTracks ?? 0;
      if ((album.ratingCompleteness ?? 0) >= 1) {
        existing.ratedAlbumCount += 1;
      } else if ((album.ratingCompleteness ?? 0) > 0) {
        existing.partialAlbumCount += 1;
      } else {
        existing.unratedAlbumCount += 1;
      }
      if (album.albumScore != null) {
        existing.scoreTotal += album.albumScore;
        existing.scoredAlbumCount += 1;
        existing.averageAlbumScore =
          existing.scoreTotal / existing.scoredAlbumCount;
      }
      rowsByYear.set(album.year, existing);
    });

    return Array.from(rowsByYear.values())
      .sort((left, right) => left.year - right.year)
      .map(({ scoreTotal: _scoreTotal, scoredAlbumCount: _scoredCount, ...row }) =>
        row,
      );
  }

  return commands.getYearProgress(request);
}

export async function getGenreProgress(request: GenreProgressRequest): Promise<GenreProgressStats[]> {
  if (!isTauriRuntime()) {
    const includedGenres = new Set(expandGenreFilterKeys(request.genres));
    const excludedGenres = new Set(
      expandGenreFilterKeys(request.excludedGenres),
    );
    const rowsByGenre = new Map<
      string,
      GenreProgressStats & { scoreTotal: number; scoredAlbumCount: number }
    >();

    mockRows.forEach((album) => {
      if (album.trackId != null) return;
      if (
        request.yearFrom != null &&
        (album.year == null || album.year < request.yearFrom)
      ) {
        return;
      }
      if (
        request.yearTo != null &&
        (album.year == null || album.year > request.yearTo)
      ) {
        return;
      }
      const genre = normalizeGenreKey(album.canonicalGenre) || "unknown";
      if (includedGenres.size > 0 && !includedGenres.has(genre)) return;
      if (excludedGenres.has(genre)) return;

      const existing = rowsByGenre.get(genre) ?? {
        genre: album.canonicalGenre?.trim() || "Unknown",
        albumCount: 0,
        ratedAlbumCount: 0,
        partialAlbumCount: 0,
        unratedAlbumCount: 0,
        trackCount: 0,
        totalSeconds: 0,
        lovedTracks: 0,
        averageAlbumScore: null,
        scoreTotal: 0,
        scoredAlbumCount: 0,
      };
      existing.albumCount += 1;
      existing.trackCount += album.totalTracks ?? 0;
      existing.totalSeconds += album.totalSeconds ?? 0;
      existing.lovedTracks += album.lovedTracks ?? 0;
      if ((album.ratingCompleteness ?? 0) >= 1) {
        existing.ratedAlbumCount += 1;
      } else if ((album.ratingCompleteness ?? 0) > 0) {
        existing.partialAlbumCount += 1;
      } else {
        existing.unratedAlbumCount += 1;
      }
      if (album.albumScore != null) {
        existing.scoreTotal += album.albumScore;
        existing.scoredAlbumCount += 1;
        existing.averageAlbumScore =
          existing.scoreTotal / existing.scoredAlbumCount;
      }
      rowsByGenre.set(genre, existing);
    });

    return Array.from(rowsByGenre.values())
      .sort(
        (left, right) =>
          right.albumCount - left.albumCount ||
          left.genre.localeCompare(right.genre),
      )
      .map(({ scoreTotal: _scoreTotal, scoredAlbumCount: _scoredCount, ...row }) =>
        row,
      );
  }

  return commands.getGenreProgress(request);
}

export async function getDiscovery(options: { refreshDailyEdition?: boolean } = {}): Promise<DiscoveryResponse> {
  if (!isTauriRuntime()) {
    if (!options.refreshDailyEdition) return mockDiscovery;
    return {
      ...mockDiscovery,
      dailyEdition: {
        ...mockDiscovery.dailyEdition,
        deepCutSnapshot: {
          ...mockDiscovery.dailyEdition.deepCutSnapshot,
          stories: [...mockDiscovery.dailyEdition.deepCutSnapshot.stories].sort(
            () => Math.random() - 0.5,
          ),
        },
        completionSnapshot: {
          ...mockDiscovery.dailyEdition.completionSnapshot,
          artistStories: [
            ...mockDiscovery.dailyEdition.completionSnapshot.artistStories,
          ].sort(() => Math.random() - 0.5),
        },
        recommendationSnapshot: {
          ...mockDiscovery.dailyEdition.recommendationSnapshot,
          anchors: mockDiscovery.dailyEdition.recommendationSnapshot.anchors.filter(
            (anchor) => anchor.signal.includes("rated recently"),
          ),
          stories: [
            ...mockDiscovery.dailyEdition.recommendationSnapshot.stories,
          ].sort(() => Math.random() - 0.5),
        },
      },
    } satisfies DiscoveryResponse;
  }

  return commands.getDiscovery(options.refreshDailyEdition ?? false);
}

export async function getCatalogRevision(): Promise<string> {
  if (!isTauriRuntime()) {
    const completedRuns = mockImportRuns.filter(
      (run) => run.status === "completed",
    );
    const latestId = completedRuns.reduce(
      (maximum, run) => Math.max(maximum, run.id),
      0,
    );
    const latestCompletion = completedRuns.reduce(
      (maximum, run) => {
        const completedAt = run.completedAt ?? run.startedAt;
        return completedAt > maximum ? completedAt : maximum;
      },
      "",
    );
    return `${completedRuns.length}:${latestId}:${latestCompletion}`;
  }

  return commands.getCatalogRevision();
}

export async function getDiscoveryDailyEdition(date: string): Promise<DiscoveryDailyEditionSnapshotResponse> {
  if (!isTauriRuntime()) {
    if (!mockDiscovery.dailyEditionArchive.availableDates.includes(date)) {
      throw new Error(`No saved Daily Edition is available for ${date}`);
    }
    return {
      dailyEdition: {
        ...mockDiscovery.dailyEdition,
        date,
      },
      archive: {
        ...mockDiscovery.dailyEditionArchive,
        isArchived: date !== mockDiscovery.dailyEditionArchive.today,
        snapshotCreatedAt: `${date}T08:00:00Z`,
      },
    } satisfies DiscoveryDailyEditionSnapshotResponse;
  }

  return commands.getDiscoveryDailyEdition(date);
}

let mockDiscoveryChartMatchesRebuilt = false;

export async function getDiscoverySourceHealth(date: string): Promise<DiscoverySourceHealthResponse> {
  if (!isTauriRuntime()) {
    const albumCount = mockStatus.albumCount;
    const now = new Date();
    const daysAgo = (days: number) => new Date(now.getTime() - days * 86_400_000).toISOString();
    const source = (
      id: string,
      label: string,
      coverageCount: number,
      totalCount: number,
      shelves: string[],
      action: DiscoverySourceHealthResponse["sources"][number]["action"],
      actionLabel: string,
      options: {
        state?: DiscoverySourceHealthResponse["sources"][number]["state"];
        lastSuccessfulUpdate?: string | null;
        freshnessLabel?: string;
        details?: string[];
        sparseReasons?: string[];
      } = {},
    ): DiscoverySourceHealthResponse["sources"][number] => ({
      id,
      label,
      state: options.state ?? (coverageCount === 0 ? "missing" : "healthy"),
      coverageCount,
      totalCount,
      coveragePercent: totalCount > 0 ? coverageCount / totalCount : 0,
      coverageLabel: `${coverageCount} of ${totalCount} covered`,
      lastSuccessfulUpdate: options.lastSuccessfulUpdate === undefined
        ? now.toISOString()
        : options.lastSuccessfulUpdate,
      freshnessLabel: options.freshnessLabel ?? "Updated today",
      shelves,
      details: options.details ?? [],
      sparseReasons: options.sparseReasons ?? [],
      action,
      actionLabel,
    });
    const sources = [
      source("ratings", "Ratings & listening signals", 420, 500, ["Deep Cuts", "Because You Played / Loved"], "open-imports", "Import ratings"),
      source("charts", "Album charts", 160, 240, ["50 Years Ago", "Chart Toppers", "Deep Cuts"], "rebuild-chart-matches", "Rebuild matches", mockDiscoveryChartMatchesRebuilt ? {} : {
        state: "stale",
        lastSuccessfulUpdate: daysAgo(400),
        freshnessLabel: "Updated 400 days ago",
        details: ["Billboard, Official UK, and VG-lista are available"],
        sparseReasons: ["Owned chart links have not been reconciled with the current library import."],
      }),
      source("musicbrainz-identities", "MusicBrainz identities", 72, 80, ["Birthdays & Memorials", "Complete the Artist"], "open-musicbrainz", "Refresh identities"),
      source("musicbrainz-releases", "MusicBrainz releases", 64, 72, ["Complete the Artist"], "open-musicbrainz", "Refresh releases", {
        sparseReasons: ["8 identified artists do not have cached official release groups yet."],
      }),
      source("lastfm", "Last.fm relationships", 110, albumCount, ["Because You Played / Loved"], "open-lastfm", "Manage Last.fm", {
        state: "stale",
        lastSuccessfulUpdate: daysAgo(45),
        freshnessLabel: "Updated 45 days ago",
        details: ["Album and artist similarity caches are checked together"],
        sparseReasons: ["Similarity coverage is limited to albums and artists that have been requested from Last.fm."],
      }),
      source("genres", "Genres", albumCount - 4, albumCount, ["Deep Cuts", "Complete the Collection"], "open-imports", "Import genres"),
      source("life-dates", "Artist life dates", 38, 80, ["Birthdays & Memorials"], "open-musicbrainz", "Refresh life dates", {
        sparseReasons: ["42 identified artists do not have an exact birth or death date."],
      }),
      source("covers", "Cover art", mockStatus.coverCount, albumCount, ["All visual shelves"], "open-covers", "Scan covers", {
        lastSuccessfulUpdate: null,
        freshnessLabel: "Never updated",
        sparseReasons: ["No owned album has cached cover art."],
      }),
    ];
    const healthyCount = sources.filter((item) => item.state === "healthy").length;
    const staleCount = sources.filter((item) => item.state === "stale").length;
    const missingCount = sources.filter((item) => item.state === "missing").length;
    return {
      checkedAt: now.toISOString(),
      editionDate: date,
      overallState: missingCount > 0 ? "missing" : staleCount > 0 ? "stale" : "healthy",
      healthyCount,
      staleCount,
      missingCount,
      sources,
    } satisfies DiscoverySourceHealthResponse;
  }
  return commands.getDiscoverySourceHealth(date);
}

export async function rebuildDiscoveryChartMatches(date: string): Promise<DiscoverySourceHealthResponse> {
  if (!isTauriRuntime()) {
    mockDiscoveryChartMatchesRebuilt = true;
    return getDiscoverySourceHealth(date);
  }
  return commands.rebuildDiscoveryChartMatches(date);
}

export async function getDiscoveryAnniversaries(anniversaryYears: number): Promise<DiscoveryAnniversaryStory[]> {
  if (!isTauriRuntime()) {
    const releaseYear = new Date().getFullYear() - anniversaryYears;
    return mockDiscovery.dailyEdition.anniversaries.map((story, index) => ({
      ...story,
      albumId: `${story.albumId}:${anniversaryYears}:${index}`,
      releaseYear,
      yearsAgo: anniversaryYears,
      evidence: story.chartEvidence.length
        ? `${story.chartEvidence.join(" · ")} · owned album`
        : `Released in ${releaseYear} · owned album · local-rating fallback`,
      selectionReason: story.chartEvidence.length
        ? `Selected from your owned ${releaseYear} releases because its imported album-chart evidence is strongest: ${story.chartEvidence.join(", ")}. Local Album Score and loved tracks only break chart ties.`
        : `Included because fewer than five owned ${releaseYear} releases matched Billboard, Official UK, or VG-lista. Local Album Score ranks it among the strongest remaining albums.`,
    }));
  }

  return commands.getDiscoveryAnniversaries(anniversaryYears);
}

export async function getDiscoveryChartSnapshot(
  request: DiscoveryChartSnapshotRequest,
): Promise<DiscoveryChartSnapshot> {
  if (!isTauriRuntime()) {
    const sourceOptions = ["billboard", "official-uk", "vg-lista"] as const;
    const source = request.random
      ? sourceOptions[Math.floor(Math.random() * sourceOptions.length)]
      : request.source ?? mockDiscovery.dailyEdition.chartSnapshot.source;
    const sourceLabel =
      source === "billboard"
        ? "Billboard Year-End Albums"
        : source === "official-uk"
          ? "Official UK Albums"
          : "VG-lista Albums";
    const availableYears =
      source === "billboard" ? [2005, 1986, 1982] : [2005, 1986, 1982];
    const year = request.random
      ? availableYears[Math.floor(Math.random() * availableYears.length)]
      : request.year && availableYears.includes(request.year)
        ? request.year
        : availableYears[0];
    const availableWeeks = source === "billboard" ? [] : [12, 34, 50];
    const week = source === "billboard"
      ? null
      : request.random
        ? availableWeeks[Math.floor(Math.random() * availableWeeks.length)]
        : request.week && availableWeeks.includes(request.week)
          ? request.week
          : availableWeeks[0];
    return {
      source,
      sourceLabel,
      year,
      week,
      availableYears,
      availableWeeks,
      stories: mockDiscovery.dailyEdition.chartSnapshot.stories.map((story, index) => ({
        ...story,
        albumId: `${story.albumId}:${source}:${year}:${week ?? "year-end"}`,
        chart: sourceLabel,
        rank: index + 1,
        chartDate: source === "billboard" ? null : `${year}-08-20`,
        chartYear: year,
        evidence: `#${index + 1} on ${sourceLabel} · owned album`,
      })),
    } satisfies DiscoveryChartSnapshot;
  }

  return commands.getDiscoveryChartSnapshot(request);
}

export async function getDiscoveryDeepCutSnapshot(
  request: DiscoveryDeepCutSnapshotRequest,
): Promise<DiscoveryDeepCutSnapshot> {
  if (!isTauriRuntime()) {
    const base = mockDiscovery.dailyEdition.deepCutSnapshot;
    const stories = base.stories.filter((story) => {
      if (request.year != null && story.releaseYear !== request.year) return false;
      if (
        request.decade != null &&
        (story.releaseYear == null ||
          story.releaseYear < request.decade ||
          story.releaseYear >= request.decade + 10)
      ) return false;
      return !request.genre || story.genre.toLowerCase() === request.genre.toLowerCase();
    });
    const shuffled = [...stories].sort(() => Math.random() - 0.5);
    return {
      ...base,
      year: request.year ?? null,
      decade: request.year == null ? request.decade ?? null : null,
      genre: request.genre ?? null,
      matchingAlbumCount: new Set(shuffled.map((story) => story.albumId)).size,
      stories: shuffled,
    } satisfies DiscoveryDeepCutSnapshot;
  }

  return commands.getDiscoveryDeepCutSnapshot(request);
}

export async function getDiscoveryCompletionSnapshot(
  request: DiscoveryCompletionSnapshotRequest,
): Promise<DiscoveryCompletionSnapshot> {
  if (!isTauriRuntime()) {
    const base = mockDiscovery.dailyEdition.completionSnapshot;
    const mode = request.mode ?? "artist";
    const periodMatches = (releaseYear: number | null) => {
      if (request.year != null) return releaseYear === request.year;
      if (request.decade == null) return true;
      return releaseYear != null &&
        releaseYear >= request.decade && releaseYear < request.decade + 10;
    };
    const genreMatches = (genre: string) =>
      !request.genre || genre.toLowerCase() === request.genre.toLowerCase();
    const artistStories = mode === "artist"
      ? base.artistStories
          .filter(
            (story) =>
              periodMatches(story.missingReleaseYear) &&
              genreMatches(story.genre),
          )
          .sort(() => Math.random() - 0.5)
      : [];
    const albumStories = mode === "album"
      ? base.albumStories
          .filter(
            (story) =>
              periodMatches(story.releaseYear) && genreMatches(story.genre),
          )
          .sort(() => Math.random() - 0.5)
      : [];
    return {
      ...base,
      mode,
      year: request.year ?? null,
      decade: request.year == null ? request.decade ?? null : null,
      genre: request.genre ?? null,
      matchingCount: mode === "artist" ? artistStories.length : albumStories.length,
      artistStories: artistStories.slice(0, 5),
      albumStories: albumStories.slice(0, 5),
    } satisfies DiscoveryCompletionSnapshot;
  }

  return commands.getDiscoveryCompletionSnapshot(request);
}

export async function getDiscoveryRecommendationSnapshot(
  request: DiscoveryRecommendationSnapshotRequest,
): Promise<DiscoveryRecommendationSnapshot> {
  if (!isTauriRuntime()) {
    const base = mockDiscovery.dailyEdition.recommendationSnapshot;
    const mode = request.mode ?? "played";
    const anchors = mode === "played"
      ? base.anchors.filter((anchor) => anchor.signal.includes("rated recently"))
      : base.anchors.filter((anchor) => anchor.signal.includes("Album score"));
    const candidates = base.stories
      .filter((story) => mode !== "sonic" || (anchors.length > 0 && story.ratedTracks === 0 && story.sonicDistance != null))
      .map((story, index) => {
        if (mode !== "sonic") return story;
        const anchor = anchors[index % anchors.length];
        return { ...story, reason: "Sonic similarity", anchorAlbumId: anchor.albumId,
          anchorAlbum: anchor.album, anchorArtist: anchor.artist,
          evidence: `Sounds like ${anchor.album} by ${anchor.artist} · ${Math.ceil(story.totalTracks * .8)}/${story.totalTracks} MP3s analyzed · 0% rated` };
      });
    const stories = [...candidates]
      .sort(() => Math.random() - 0.5)
      .slice(0, 6);
    return {
      ...base,
      mode,
      anchors,
      matchingCount: candidates.length,
      lastfmLinkedCount: mode === "sonic" ? 0 : candidates.filter((story) => ["Related album", "Similar artist"].includes(story.reason)).length,
      sonicLinkedCount: candidates.filter((story) => story.sonicDistance != null).length,
      sonicNote: mode === "sonic" ? `${anchors.length} of ${anchors.length} anchors have current sound analysis · at least 50% MP3 coverage per album. Refresh as analysis completes.` : base.sonicNote,
      stories,
      evidence: mode === "sonic" ? `${anchors.length} high-score or loved anchors · similar albums with no rated tracks` : mode === "played"
        ? `${anchors.length} recent rating threads · suggestions are under 50% rated`
        : `${anchors.length} high-score or loved anchors · suggestions are under 50% rated`,
    } satisfies DiscoveryRecommendationSnapshot;
  }

  return commands.getDiscoveryRecommendationSnapshot(request);
}

function mockDiscoveryMixerSeedOptions(): DiscoveryMixerSeedOption[] {
  const albumRows = mockRows.filter(
    (row) => row.trackId === null && row.album != null && row.albumArtistDisplay != null,
  );
  const artistOptions = mockArtists.map((artist) => ({
    kind: "artist" as const,
    id: artist.id,
    title: artist.name,
    subtitle: `${artist.albumCount} ${artist.albumCount === 1 ? "album" : "albums"} · ${artist.topGenre ?? "Genre unknown"}`,
    artist: null,
    coverPath:
      albumRows.find(
        (row) => normalizeArtistKey(row.albumArtistDisplay) === artist.id,
      )?.coverPath ?? null,
  }));
  const albumOptions = albumRows.map((row) => ({
    kind: "album" as const,
    id: row.albumId,
    title: row.album ?? "Untitled album",
    subtitle: `${row.albumArtistDisplay ?? "Unknown Artist"}${row.releaseYear == null ? "" : ` · ${row.releaseYear}`} · ${row.canonicalGenre ?? "Genre unknown"}`,
    artist: row.albumArtistDisplay,
    coverPath: row.coverPath,
  }));
  return [...artistOptions, ...albumOptions];
}

export async function getDiscoveryMixerSeedOptions(
  request: DiscoveryMixerSeedSearchRequest,
): Promise<DiscoveryMixerSeedOption[]> {
  if (isTauriRuntime()) {
    return commands.getDiscoveryMixerSeedOptions(request);
  }

  const query = request.query?.trim().toLocaleLowerCase() ?? "";
  return mockDiscoveryMixerSeedOptions()
    .filter((option) => !request.kind || option.kind === request.kind)
    .filter(
      (option) =>
        !query ||
        option.title.toLocaleLowerCase().includes(query) ||
        option.subtitle.toLocaleLowerCase().includes(query),
    )
    .slice(0, Math.min(40, Math.max(4, request.limit ?? 16)));
}

function mockMixerFamiliarity(row: BrowseRow) {
  const completion = Math.min(1, Math.max(0, row.ratingCompleteness ?? 0));
  const score = Math.min(1, Math.max(0, (row.albumScore ?? 0) / 400));
  const loved = Math.min(1, Math.max(0, (row.lovedTracks ?? 0) / 3));
  return completion * 0.7 + score * 0.2 + loved * 0.1;
}

export async function getDiscoveryMixer(
  request: DiscoveryMixerRequest,
): Promise<DiscoveryMixerResponse> {
  if (isTauriRuntime()) {
    return commands.getDiscoveryMixer(request);
  }

  const allOptions = mockDiscoveryMixerSeedOptions();
  const seeds = request.seeds
    .map((seed) =>
      allOptions.find(
        (option) => option.kind === seed.kind && option.id === seed.id,
      ),
    )
    .filter((seed): seed is DiscoveryMixerSeedOption => seed != null)
    .filter(
      (seed, index, values) =>
        values.findIndex(
          (candidate) => candidate.kind === seed.kind && candidate.id === seed.id,
        ) === index,
    )
    .slice(0, 8);
  if (seeds.length < 2) {
    throw new Error("Choose at least two different local artists or albums.");
  }

  const explorePercent = Math.min(100, Math.max(0, request.explorePercent ?? 50));
  const explore = explorePercent / 100;
  const resultLimit = Math.min(20, Math.max(4, request.limit ?? 12));
  const excludedAlbumIds = new Set(
    seeds.filter((seed) => seed.kind === "album").map((seed) => seed.id),
  );
  const excludedArtists = new Set(
    seeds.map((seed) =>
      normalizeArtistKey(seed.kind === "artist" ? seed.title : seed.artist),
    ),
  );
  const identities = new Set<string>();
  const candidates = mockRows
    .filter(
      (row) =>
        row.trackId === null &&
        row.album != null &&
        row.albumArtistDisplay != null &&
        !excludedAlbumIds.has(row.albumId) &&
        !excludedArtists.has(normalizeArtistKey(row.albumArtistDisplay)),
    )
    .filter((row) => {
      const identity = `${normalizeArtistKey(row.albumArtistDisplay)}\u0000${row.album?.trim().toLocaleLowerCase()}`;
      if (identities.has(identity)) return false;
      identities.add(identity);
      return true;
    })
    .map((row, index) => {
      const familiarity = mockMixerFamiliarity(row);
      const preference = (1 - explore) * familiarity + explore * (1 - familiarity);
      const primarySeed = index % seeds.length;
      const secondarySeed = seeds.length > 1 ? (index + 1) % seeds.length : primarySeed;
      const strength = 0.92 - (index % 4) * 0.07;
      return {
        row,
        primarySeed,
        secondarySeed,
        score: strength * 0.55 + preference * 0.3 + 0.15,
        strength,
      };
    })
    .sort(
      (left, right) =>
        right.score - left.score || left.row.albumId.localeCompare(right.row.albumId),
    );

  const artistLoads = new Map<string, number>();
  const selected = [...candidates]
    .sort((left, right) => {
      const leftLoad = artistLoads.get(normalizeArtistKey(left.row.albumArtistDisplay)) ?? 0;
      const rightLoad = artistLoads.get(normalizeArtistKey(right.row.albumArtistDisplay)) ?? 0;
      return (
        right.score - rightLoad * 0.18 - (left.score - leftLoad * 0.18) ||
        left.row.albumId.localeCompare(right.row.albumId)
      );
    })
    .slice(0, resultLimit);
  selected.forEach(({ row }) => {
    const key = normalizeArtistKey(row.albumArtistDisplay);
    artistLoads.set(key, (artistLoads.get(key) ?? 0) + 1);
  });

  const recommendations = selected.map(
    ({ row, primarySeed, secondarySeed, score, strength }) => {
      const seed = seeds[primarySeed];
      const secondSeed = seeds[secondarySeed];
      const reason = seed.kind === "album" ? "Related album" : "Similar artist";
      const balanceLabel =
        explorePercent < 40 ? "Familiar" : explorePercent > 60 ? "Explore" : "Balanced";
      const lovedTracks = row.lovedTracks ?? 0;
      return {
        albumId: row.albumId,
        album: row.album ?? "Untitled album",
        artist: row.albumArtistDisplay ?? "Unknown Artist",
        releaseYear: row.releaseYear,
        genre: row.canonicalGenre ?? "Genre unknown",
        coverPath: row.coverPath,
        ratingCompleteness: row.ratingCompleteness ?? 0,
        reason,
        seedLabels: [...new Set([seed.title, secondSeed.title])],
        evidence: [
          `${reason === "Related album" ? "Related to" : "Last.fm links this artist to"} ${seed.title} · ${Math.round(strength * 100)}% match`,
          `Also connects to ${secondSeed.title}`,
          `${balanceLabel} balance signal · ${Math.round((row.ratingCompleteness ?? 0) * 100)}% of tracks rated · ${lovedTracks} loved ${lovedTracks === 1 ? "track" : "tracks"}`,
        ],
        rankingScore: Math.round(score * 1_000_000) / 1_000_000,
      };
    },
  );

  return {
    seeds,
    explorePercent,
    matchingCount: candidates.length,
    lastfmLinkedCount: candidates.length,
    recommendations,
    evidence: `${candidates.length} cached Last.fm matches · ${candidates.length} local candidates · duplicate albums and seed artists excluded`,
  } satisfies DiscoveryMixerResponse;
}

export async function getDiscoveryShelfExplorer(
  request: DiscoveryShelfExplorerRequest,
): Promise<DiscoveryShelfExplorerResponse> {
  if (isTauriRuntime()) {
    return commands.getDiscoveryShelfExplorer(request);
  }

  const limit = Math.min(50, Math.max(1, request.limit ?? 24));
  const offset = Math.max(0, request.offset ?? 0);
  const seed = request.seed ?? 7_311_989;
  const query = request.query?.trim().toLowerCase() || null;
  const base: DiscoveryShelfExplorerResponse = {
    shelf: request.shelf,
    title: "",
    evidenceNote: "",
    total: 0,
    limit,
    offset,
    seed,
    anniversaryYears: request.anniversaryYears ?? null,
    eventType: request.eventType ?? null,
    source: request.source ?? null,
    sourceLabel: null,
    year: request.year ?? null,
    week: request.week ?? null,
    decade: request.year == null ? request.decade ?? null : null,
    genre: request.genre ?? null,
    mode: request.mode ?? null,
    connection: request.connection ?? null,
    query,
    sort: request.sort ?? "",
    availableYears: [],
    availableWeeks: [],
    availableGenres: [],
    anniversaries: [],
    lifeEvents: [],
    chartStories: [],
    deepCuts: [],
    artistCompletions: [],
    albumCompletions: [],
    recommendations: [],
    anchors: [],
  };
  const page = <T,>(items: T[]) => items.slice(offset, offset + limit);
  const matches = (...values: Array<string | null | undefined>) =>
    !query || values.some((value) => value?.toLowerCase().includes(query));

  if (request.shelf === "anniversaries") {
    const years = request.anniversaryYears ?? 50;
    const source = request.source ?? "all";
    const original = await getDiscoveryAnniversaries(years);
    let items = Array.from({ length: Math.max(30, original.length) }, (_, index) => {
      const story = original[index % original.length];
      return { ...story, albumId: `${story.albumId}:explorer:${index}` };
    }).filter((story) => {
      const sourceMatches = source === "all" ||
        (source === "uncharted" && story.chartEvidence.length === 0) ||
        story.chartEvidence.some((evidence) =>
          evidence.toLowerCase().startsWith(source.replace("official-uk", "official uk")),
        );
      return sourceMatches && matches(story.album, story.artist, story.evidence);
    });
    if (request.sort === "artist") items.sort((a, b) => a.artist.localeCompare(b.artist));
    if (request.sort === "album") items.sort((a, b) => a.album.localeCompare(b.album));
    return {
      ...base,
      title: `${years}-Year Album Anniversaries`,
      evidenceNote: "Owned anniversary releases ranked by imported album-chart evidence, with local ratings only breaking ties and filling gaps.",
      total: items.length,
      anniversaryYears: years,
      source,
      sort: request.sort ?? "chart",
      anniversaries: page(items),
    };
  }

  if (request.shelf === "life-events") {
    const eventType = request.eventType ?? "birthday";
    let items = mockDiscovery.dailyEdition.lifeEvents
      .filter((story) => story.eventType === eventType)
      .filter((story) => matches(story.artist, story.eventDate, story.evidence));
    if (request.sort === "loved") items = [...items].sort((a, b) => b.lovedTracks - a.lovedTracks);
    if (request.sort === "name") items = [...items].sort((a, b) => a.artist.localeCompare(b.artist));
    return {
      ...base,
      title: eventType === "birthday" ? "Artist Birthdays" : "Artist Memorials",
      evidenceNote: "MusicBrainz person dates matched to today, with local album and loved-track counts as evidence.",
      total: items.length,
      eventType,
      sort: request.sort ?? "albums",
      lifeEvents: page(items),
    };
  }

  if (request.shelf === "charts") {
    const snapshot = await getDiscoveryChartSnapshot({
      source: request.source as DiscoveryChartSnapshotRequest["source"],
      year: request.year,
      week: request.week,
    });
    let items = Array.from({ length: Math.max(30, snapshot.stories.length) }, (_, index) => {
      const story = snapshot.stories[index % snapshot.stories.length];
      return { ...story, albumId: `${story.albumId}:explorer:${index}`, rank: index + 1 };
    }).filter((story) => matches(story.title, story.artist, story.chart, story.evidence));
    if (request.sort === "artist") items.sort((a, b) => a.artist.localeCompare(b.artist));
    if (request.sort === "album") items.sort((a, b) => a.title.localeCompare(b.title));
    return {
      ...base,
      title: "Chart Toppers From…",
      evidenceNote: "Imported chart rows matched to owned albums; duplicate rows collapse to each album's best position.",
      total: items.length,
      source: snapshot.source,
      sourceLabel: snapshot.sourceLabel,
      year: snapshot.year,
      week: snapshot.week,
      availableYears: snapshot.availableYears,
      availableWeeks: snapshot.availableWeeks,
      sort: request.sort ?? "rank",
      chartStories: page(items),
    };
  }

  if (request.shelf === "deep-cuts") {
    const snapshot = await getDiscoveryDeepCutSnapshot(request);
    let items = Array.from({ length: Math.max(30, snapshot.stories.length) }, (_, index) => {
      const story = snapshot.stories[index % snapshot.stories.length];
      return { ...story, trackId: story.trackId * 100 + index };
    }).filter((story) => matches(story.title, story.album, story.artist, story.genre, story.evidence));
    if (request.sort === "rating") items.sort((a, b) => b.albumRating - a.albumRating);
    if (request.sort === "newest") items.sort((a, b) => (b.releaseYear ?? 0) - (a.releaseYear ?? 0));
    if (request.sort === "artist") items.sort((a, b) => a.artist.localeCompare(b.artist));
    if (request.sort === "track") items.sort((a, b) => a.title.localeCompare(b.title));
    return {
      ...base,
      title: "Deep Cuts",
      evidenceNote: "One unrated, unloved, non-opening track per highly rated album, excluding imported singles-chart matches.",
      total: items.length,
      year: snapshot.year,
      decade: snapshot.decade,
      genre: snapshot.genre,
      availableYears: snapshot.availableYears,
      availableGenres: snapshot.availableGenres,
      sort: request.sort ?? "rating",
      deepCuts: page(items),
    };
  }

  if (request.shelf === "completion") {
    const snapshot = await getDiscoveryCompletionSnapshot({
      mode: request.mode as DiscoveryCompletionSnapshotRequest["mode"],
      year: request.year,
      decade: request.decade,
      genre: request.genre,
    });
    const mode = snapshot.mode;
    const copies = <T,>(items: T[], mutate: (item: T, index: number) => T) =>
      Array.from({ length: Math.max(30, items.length) }, (_, index) =>
        mutate(items[index % items.length], index),
      );
    let artistItems = mode === "artist"
      ? copies(snapshot.artistStories, (story, index) => ({ ...story, artistId: `${story.artistId}:explorer:${index}` }))
          .filter((story) => matches(story.artist, story.missingReleaseTitle, story.genre, story.evidence))
      : [];
    let albumItems = mode === "album"
      ? copies(snapshot.albumStories, (story, index) => ({ ...story, albumId: `${story.albumId}:explorer:${index}` }))
          .filter((story) => matches(story.album, story.artist, story.genre, story.evidence))
      : [];
    if (request.sort === "artist") {
      artistItems.sort((a, b) => a.artist.localeCompare(b.artist));
      albumItems.sort((a, b) => a.artist.localeCompare(b.artist));
    }
    return {
      ...base,
      title: "Complete the Collection",
      evidenceNote: mode === "artist"
        ? "Official MusicBrainz album groups compared with owned titles and saved release decisions."
        : "Owned albums with at least one unrated track, calculated from rated and total track counts.",
      total: mode === "artist" ? artistItems.length : albumItems.length,
      mode,
      year: snapshot.year,
      decade: snapshot.decade,
      genre: snapshot.genre,
      availableYears: snapshot.availableYears,
      availableGenres: snapshot.availableGenres,
      sort: request.sort ?? (mode === "artist" ? "most-missing" : "most-unrated"),
      artistCompletions: page(artistItems),
      albumCompletions: page(albumItems),
    };
  }

  const snapshot = await getDiscoveryRecommendationSnapshot({
    mode: request.mode as DiscoveryRecommendationSnapshotRequest["mode"],
  });
  const connection = request.connection ?? "all";
  const previewCount = snapshot.mode === "sonic" ? snapshot.stories.length : snapshot.stories.length ? Math.max(30, snapshot.stories.length) : 0;
  let items = Array.from({ length: previewCount }, (_, index) => {
    const story = snapshot.stories[index % snapshot.stories.length];
    return { ...story, albumId: `${story.albumId}:explorer:${index}` };
  }).filter((story) => {
    const connectionMatches = connection === "all" ||
      (connection === "lastfm" && ["Related album", "Similar artist"].includes(story.reason)) ||
      (connection === "sonic" && story.sonicDistance != null) ||
      (connection === "related" && story.reason === "Related album") ||
      (connection === "similar" && story.reason === "Similar artist") ||
      (connection === "genre" && story.reason === "Shared genre");
    return connectionMatches && matches(story.album, story.artist, story.anchorAlbum, story.anchorArtist, story.evidence);
  });
  if (request.sort === "least-rated") items.sort((a, b) => (a.ratingCompleteness ?? 0) - (b.ratingCompleteness ?? 0));
  if (request.sort === "artist") items.sort((a, b) => a.artist.localeCompare(b.artist));
  if (request.sort === "album") items.sort((a, b) => a.album.localeCompare(b.album));
  return {
    ...base,
    title: snapshot.mode === "sonic" ? "Similar unrated albums" : snapshot.mode === "played" ? "Because You Played…" : "Because You Loved…",
    evidenceNote: snapshot.mode === "sonic" ? `Sound neighbors with no rated tracks. ${snapshot.sonicNote}` : `Rating activity or loved/high-score anchors connected through sound, cached Last.fm data and genre fallback; candidates remain under 50% rated. ${snapshot.sonicNote}`,
    total: items.length,
    mode: snapshot.mode,
    connection,
    sort: request.sort ?? "relevance",
    recommendations: page(items),
    anchors: snapshot.anchors,
  };
}

export async function getSettings(): Promise<AppSettings> {
  if (!isTauriRuntime()) {
    return mockSettings;
  }

  const settings = normalizeSettings(
    completed(await commands.getSettings()),
  );
  cacheSettings(settings);
  return settings;
}

let mockMusicDoctorSyncedAt: string | null = null;

export async function getMusicDoctorStatus(): Promise<MusicDoctorStatus> {
  if (!isTauriRuntime()) {
    return {
      databasePath: mockSettings.musicDoctorDatabasePath,
      resolvedPath:
        "C:\\Users\\jtill\\AppData\\Roaming\\com.musicdoctor.desktop\\music-doctor.db",
      exists: true,
      valid: true,
      state: mockMusicDoctorSyncedAt ? "available" : "stale",
      message: mockMusicDoctorSyncedAt
        ? "Music Doctor quality data is current."
        : "Music Doctor has a completed scan ready to sync.",
      schemaVersion: 1,
      fileSizeBytes: 817_000_000,
      latestScanId: 1,
      latestScanStatus: "completed",
      latestScanCompletedAt: "2026-08-10T22:15:00Z",
      sourceCount: 3,
      totalFiles: 1_258_055,
      audioFiles: 1_109_052,
      audioAlbums: 72_929,
      matchedTracks: mockMusicDoctorSyncedAt ? 1_108_057 : 0,
      unmatchedLibraryTracks: mockMusicDoctorSyncedAt ? 35 : 0,
      unmatchedDoctorAudio: mockMusicDoctorSyncedAt ? 960 : 0,
      fileIssueCount: mockMusicDoctorSyncedAt ? 35 : 0,
      lastSyncedAt: mockMusicDoctorSyncedAt,
      needsSync: !mockMusicDoctorSyncedAt,
      syncInProgress: false,
      sources: [
        {
          path: "D:\\MUSIC",
          enabled: true,
          lastScanAt: "2026-08-10T22:15:00Z",
          fileCount: 1_155_400,
          totalBytes: 13_400_000_000_000,
        },
        {
          path: "G:\\_BACKUP\\SCORES",
          enabled: true,
          lastScanAt: "2026-08-10T22:15:00Z",
          fileCount: 69_200,
          totalBytes: 850_000_000_000,
        },
        {
          path: "H:\\Synthwave",
          enabled: true,
          lastScanAt: "2026-08-10T22:15:00Z",
          fileCount: 33_455,
          totalBytes: 420_000_000_000,
        },
      ],
      formatStats: [
        { format: "MP3", fileCount: 1_109_052, totalBytes: 14_670_000_000_000 },
      ],
      bitrateStats: [
        { band: "320+ kbps", sortOrder: 5, fileCount: 980_983, totalBytes: 0 },
        { band: "192–319 kbps", sortOrder: 4, fileCount: 99_611, totalBytes: 0 },
        { band: "Below 192 kbps", sortOrder: 3, fileCount: 28_458, totalBytes: 0 },
      ],
    };
  }

  return commands.getMusicDoctorStatus();
}

export async function syncMusicDoctor(): Promise<MusicDoctorSyncResult> {
  if (!isTauriRuntime()) {
    mockMusicDoctorSyncedAt = new Date().toISOString();
    return {
      syncRunId: 1,
      databasePath: mockSettings.musicDoctorDatabasePath,
      scanId: 1,
      scanCompletedAt: "2026-08-10T22:15:00Z",
      totalFiles: 1_258_055,
      audioFiles: 1_109_052,
      audioAlbums: 72_929,
      matchedTracks: 1_108_057,
      unmatchedLibraryTracks: 35,
      unmatchedDoctorAudio: 960,
      fileIssueCount: 35,
      durationMs: 5_200,
      completedAt: mockMusicDoctorSyncedAt,
    };
  }

  return commands.syncMusicDoctor();
}

export async function getAiKeyStatus(): Promise<AiKeyStatus> {
  if (!isTauriRuntime()) {
    return {
      configured: false,
      source: "none",
      model: "gpt-6-luna",
    } satisfies AiKeyStatus;
  }

  return commands.getAiKeyStatus();
}

export async function saveOpenAiApiKey(apiKey: string): Promise<AiKeyStatus> {
  if (!isTauriRuntime()) {
    throw new Error(
      "OpenAI keys can only be stored by the Tauri desktop app.",
    );
  }

  return commands.saveOpenaiApiKey(apiKey);
}

export async function deleteOpenAiApiKey(): Promise<AiKeyStatus> {
  if (!isTauriRuntime()) {
    throw new Error(
      "OpenAI keys can only be removed by the Tauri desktop app.",
    );
  }

  return commands.deleteOpenaiApiKey();
}

export async function testOpenAiConnection(): Promise<AiConnectionTest> {
  if (!isTauriRuntime()) {
    throw new Error("OpenAI connection tests require the Tauri desktop app.");
  }

  return commands.testOpenaiConnection();
}

export async function getDeemixCredentialStatus(): Promise<DeemixCredentialStatus> {
  if (!isTauriRuntime()) {
    return {
      configured: false,
      source: "none",
    } satisfies DeemixCredentialStatus;
  }
  return commands.getDeemixCredentialStatus();
}

export async function saveDeemixArl(arl: string): Promise<DeemixConnectionTest> {
  if (!isTauriRuntime()) {
    throw new Error(
      "Tidal credentials can only be stored by the Tauri desktop app.",
    );
  }
  return commands.saveDeemixArl(arl);
}

export async function deleteDeemixArl(): Promise<DeemixCredentialStatus> {
  if (!isTauriRuntime()) {
    throw new Error(
      "Tidal credentials can only be removed by the Tauri desktop app.",
    );
  }
  return commands.deleteDeemixArl();
}

export async function testDeemixConnection(): Promise<DeemixConnectionTest> {
  if (!isTauriRuntime()) {
    throw new Error("Tidal connection tests require the Tauri desktop app.");
  }
  return commands.testDeemixConnection();
}

export async function getDiscogsCredentialStatus(): Promise<DiscogsCredentialStatus> {
  if (!isTauriRuntime()) {
    return {
      configured: true,
      source: "windowsCredentialManager",
    } satisfies DiscogsCredentialStatus;
  }
  return commands.getDiscogsCredentialStatus();
}

export async function saveDiscogsCredentials(input: SaveDiscogsCredentialsRequest): Promise<DiscogsConnectionTest> {
  if (!isTauriRuntime()) {
    throw new Error(
      "Discogs credentials can only be stored by the Tauri desktop app.",
    );
  }
  return commands.saveDiscogsCredentials(input);
}

export async function deleteDiscogsCredentials(): Promise<DiscogsCredentialStatus> {
  if (!isTauriRuntime()) {
    throw new Error(
      "Discogs credentials can only be removed by the Tauri desktop app.",
    );
  }
  return commands.deleteDiscogsCredentials();
}

export async function testDiscogsConnection(): Promise<DiscogsConnectionTest> {
  if (!isTauriRuntime()) {
    throw new Error("Discogs connection tests require the Tauri desktop app.");
  }
  return commands.testDiscogsConnection();
}

export async function getLastFmCredentialStatus(): Promise<LastFmCredentialStatus> {
  if (!isTauriRuntime()) {
    return { configured: false, source: "none" } satisfies LastFmCredentialStatus;
  }
  return commands.getLastfmCredentialStatus();
}

export async function saveLastFmApiKey(input: SaveLastFmApiKeyRequest): Promise<LastFmConnectionTest> {
  if (!isTauriRuntime()) {
    throw new Error("Last.fm API keys can only be stored by the Tauri desktop app.");
  }
  return commands.saveLastfmApiKey(input);
}

export async function deleteLastFmApiKey(): Promise<LastFmCredentialStatus> {
  if (!isTauriRuntime()) {
    throw new Error("Last.fm API keys can only be removed by the Tauri desktop app.");
  }
  return commands.deleteLastfmApiKey();
}

export async function testLastFmConnection(): Promise<LastFmConnectionTest> {
  if (!isTauriRuntime()) {
    throw new Error("Last.fm connection tests require the Tauri desktop app.");
  }
  return commands.testLastfmConnection();
}

export async function refreshLastFmArtistImages(limit = 50): Promise<LastFmArtistImageRefreshSummary> {
  if (!isTauriRuntime()) {
    return {
      requested: 0,
      downloaded: 0,
      unavailable: 0,
      failed: 0,
      remaining: 0,
      message: "Portrait sync is available in the desktop app.",
    } satisfies LastFmArtistImageRefreshSummary;
  }
  return (commands.refreshLastfmArtistImages(limit)).then((summary) => { invalidateArtwork(); return summary; });
}

/**
 * Queues the album singles job and returns at once; follow it through the activity feed.
 * `limit` 0 means every artist that is due. `force` rechecks artists even when their
 * last check is still current.
 */
export async function startTrackSingles(limit: number, force = false): Promise<number> {
  if (!isTauriRuntime()) {
    throw new Error("Finding album singles is available in the desktop app.");
  }
  return commands.startTrackSingles(limit, force);
}

export async function getTrackSinglesStatus(): Promise<TrackSinglesStatus> {
  if (!isTauriRuntime()) {
    return {
      checkableArtists: 0,
      nameMatchedArtists: 0,
      checkedArtists: 0,
      dueArtists: 0,
      confirmedSingles: 0,
      possibleSingles: 0,
      lastCheckedAt: null,
    } satisfies TrackSinglesStatus;
  }
  return commands.getTrackSinglesStatus();
}

export async function getLastFmArtistPopularity(
  artistId: string,
  forceRefresh = false,
): Promise<LastFmArtistPopularity> {
  if (!isTauriRuntime()) {
    const artist = mockArtists.find((candidate) => candidate.id === artistId);
    const rows = mockRows.filter(
      (row) =>
        row.trackId != null &&
        normalizeArtistKey(row.albumArtistDisplay ?? row.displayArtist ?? "") ===
          artistId,
    );
    const previewTrackCount = Math.min(artist?.trackCount ?? rows.length, 10);
    const artistOffset = Math.max(
      mockArtists.findIndex((candidate) => candidate.id === artistId),
      0,
    );
    return {
      artistId,
      artistName: artist?.name ?? artistId,
      sourceUrl: "https://www.last.fm/music/" + encodeURIComponent(artist?.name ?? artistId),
      fetchedAt: new Date().toISOString(),
      cached: !forceRefresh,
      stale: false,
      tracks: Array.from({ length: previewTrackCount }, (_, index) => {
        const row = rows[index] ?? rows[0];
        return {
          rank: index + 1,
          trackId: row?.trackId ?? 100_000 + artistOffset * 100 + index,
          albumId: row?.albumId ?? `preview:${artistId}`,
          album: row?.album ?? "Local library",
          year: row?.year ?? null,
          title: row?.title ?? `Popular track ${index + 1}`,
          artist:
            row?.displayArtist ??
            row?.albumArtistDisplay ??
            artist?.name ??
            artistId,
          listeners: 180_000 - index * 12_000,
          playCount: 640_000 - index * 38_000,
          seconds: row?.trackSeconds ?? 180 + index * 7,
          sourceUrl: null,
        };
      }),
      message: previewTrackCount
        ? "Popular local tracks matched from Last.fm."
        : "No Last.fm popular tracks matched this local library preview.",
    } satisfies LastFmArtistPopularity;
  }
  return commands.getLastfmArtistPopularity(artistId,
    forceRefresh).then(completed);
}

export async function getLastFmArtistSimilarity(
  artistId: string,
  forceRefresh = false,
): Promise<LastFmArtistSimilarity> {
  if (!isTauriRuntime()) {
    const artist = mockArtists.find((candidate) => candidate.id === artistId);
    const artistName = artist?.name ?? artistId;
    const localCandidates = mockArtists
      .filter((candidate) => candidate.id !== artistId)
      .slice(0, 10);
    const missingCandidates = ["Sparks", "Big Star"];
    const artists = [
      ...localCandidates.map((candidate, index) => ({
        rank: index + 1,
        name: candidate.name,
        musicbrainzMbid: candidate.musicBrainzMbid ?? null,
        matchScore: Math.max(0.35, 0.96 - index * 0.055),
        sourceUrl:
          "https://www.last.fm/music/" + encodeURIComponent(candidate.name),
        localArtistId: candidate.id,
        localArtistName: candidate.name,
        localAlbumCount: candidate.albumCount,
        portraitAvailable: candidate.portraitAvailable ?? false,
        representativeAlbumId: candidate.representativeAlbumId ?? null,
        representativeAlbum: candidate.representativeAlbum ?? null,
        representativeCoverPath: candidate.representativeCoverPath ?? null,
      })),
      ...missingCandidates.map((name, index) => ({
        rank: localCandidates.length + index + 1,
        name,
        musicbrainzMbid: null,
        matchScore: 0.42 - index * 0.04,
        sourceUrl: "https://www.last.fm/music/" + encodeURIComponent(name),
        localArtistId: null,
        localArtistName: null,
        localAlbumCount: 0,
        portraitAvailable: false,
        representativeAlbumId: null,
        representativeAlbum: null,
        representativeCoverPath: null,
      })),
    ];
    return {
      artistId,
      artistName,
      sourceUrl:
        "https://www.last.fm/music/" +
        encodeURIComponent(artistName) +
        "/+similar",
      fetchedAt: new Date().toISOString(),
      cached: !forceRefresh,
      stale: false,
      artists,
      message: `Showing ${artists.length} similar artists; ${localCandidates.length} are in this library.`,
    } satisfies LastFmArtistSimilarity;
  }
  return commands.getLastfmArtistSimilarity(artistId,
    forceRefresh).then(completed);
}

export async function getLastFmArtistConstellationBranch(
  rootArtistId: string,
  branchName: string,
  branchMbid: string | null,
): Promise<LastFmArtistSimilarity> {
  if (!isTauriRuntime()) {
    const branch = mockArtists.find(
      (candidate) =>
        candidate.id === branchName ||
        candidate.name.toLocaleLowerCase() === branchName.toLocaleLowerCase(),
    );
    const branchArtistName = branch?.name ?? branchName;
    const localCandidates = mockArtists
      .filter(
        (candidate) =>
          candidate.id !== rootArtistId &&
          candidate.name.toLocaleLowerCase() !== branchArtistName.toLocaleLowerCase(),
      )
      .slice(0, 8);
    const missingName = `${branchArtistName} Collective`;
    const artists = [
      ...localCandidates.map((candidate, index) => ({
        rank: index + 1,
        name: candidate.name,
        musicbrainzMbid: candidate.musicBrainzMbid ?? null,
        matchScore: Math.max(0.32, 0.88 - index * 0.07),
        sourceUrl:
          "https://www.last.fm/music/" + encodeURIComponent(candidate.name),
        localArtistId: candidate.id,
        localArtistName: candidate.name,
        localAlbumCount: candidate.albumCount,
        portraitAvailable: candidate.portraitAvailable ?? false,
        representativeAlbumId: candidate.representativeAlbumId ?? null,
        representativeAlbum: candidate.representativeAlbum ?? null,
        representativeCoverPath: candidate.representativeCoverPath ?? null,
      })),
      {
        rank: localCandidates.length + 1,
        name: missingName,
        musicbrainzMbid: null,
        matchScore: 0.31,
        sourceUrl:
          "https://www.last.fm/music/" + encodeURIComponent(missingName),
        localArtistId: null,
        localArtistName: null,
        localAlbumCount: 0,
        portraitAvailable: false,
        representativeAlbumId: null,
        representativeAlbum: null,
        representativeCoverPath: null,
      },
    ];
    return {
      artistId: branch?.id ?? branchArtistName.toLocaleLowerCase(),
      artistName: branchArtistName,
      sourceUrl:
        "https://www.last.fm/music/" +
        encodeURIComponent(branchArtistName) +
        "/+similar",
      fetchedAt: new Date().toISOString(),
      cached: true,
      stale: false,
      artists,
      message: `Showing ${artists.length} similar artists for ${branchArtistName}.`,
    } satisfies LastFmArtistSimilarity;
  }
  return commands.getLastfmArtistConstellationBranch(rootArtistId,
      branchName,
      branchMbid).then(completed);
}

export async function getArtistBiography(
  artistId: string,
  forceRefresh = false,
): Promise<ArtistBiography> {
  if (!isTauriRuntime()) {
    const artist = mockArtists.find((candidate) => candidate.id === artistId);
    const artistName = artist?.name ?? artistId;
    return {
      artistId,
      artistName,
      musicbrainzMbid: "12345678-1234-1234-1234-123456789abc",
      wikidataId: "Q12345",
      wikipediaLanguage: "en",
      wikipediaTitle: artistName,
      biography: `${artistName} is shown here with a cached Wikipedia biography preview. In the desktop app, the artist's verified MusicBrainz identity resolves its Wikidata item and Wikipedia article, and the resulting text is stored locally for future visits.`,
      sourceUrl:
        "https://en.wikipedia.org/wiki/" +
        encodeURIComponent(artistName.replace(/ /g, "_")),
      fetchedAt: new Date().toISOString(),
      cached: !forceRefresh,
      stale: false,
      message: "Biography loaded from Wikipedia.",
    } satisfies ArtistBiography;
  }
  return commands.getArtistBiography(artistId, forceRefresh);
}

export async function getAlbumReview(albumId: string, forceRefresh = false): Promise<AlbumReview> {
  if (!isTauriRuntime()) {
    const album = mockRows.find((row) => row.albumId === albumId);
    const albumTitle = album?.album ?? "Untitled album";
    const albumArtist =
      album?.albumArtistDisplay ?? album?.displayArtist ?? "Unknown Artist";
    return {
      albumId,
      albumArtist,
      albumTitle,
      releaseGroupMbid: "57f5e7c8-2a6e-34a0-b4cd-0e77695bc36f",
      reviewId: "58496ed0-35c4-46b0-b87a-986ce03ce19d",
      review: `${albumTitle} balances immediate hooks with details that reward repeat listening. Its strongest moments feel effortless, but the sequencing and production reveal a record built with more care than its surface suggests. This CritiqueBrainz preview demonstrates the full album-review layout while the desktop app resolves the exact MusicBrainz release group and caches the selected community review locally.`,
      reviewerName: "CritiqueBrainz reviewer",
      rating: 4,
      language: "en",
      reviewSource: null,
      sourceUrl:
        "https://critiquebrainz.org/review/58496ed0-35c4-46b0-b87a-986ce03ce19d",
      licenseId: "CC BY-SA 3.0",
      licenseName: "Creative Commons Attribution-ShareAlike 3.0 Unported",
      licenseUrl: "https://creativecommons.org/licenses/by-sa/3.0/",
      fetchedAt: new Date().toISOString(),
      cached: !forceRefresh,
      stale: false,
      message: "Album review loaded from CritiqueBrainz.",
    } satisfies AlbumReview;
  }
  return commands.getAlbumReview(albumId, forceRefresh);
}

export async function getLastFmAlbumPopularity(
  artistId: string,
  albumId: string,
): Promise<LastFmAlbumPopularity> {
  if (!isTauriRuntime()) {
    const rows = mockRows.filter(
      (row) => row.trackId != null && row.albumId === albumId,
    );
    return {
      artistId,
      albumId,
      sourceUrl: null,
      fetchedAt: new Date().toISOString(),
      totalTracks: rows.length,
      resolvedTracks: rows.length,
      availableTracks: rows.length,
      stale: false,
      tracks: rows.map((row, index) => ({
        trackId: row.trackId ?? 0,
        title: row.title ?? "Untitled",
        listeners: Math.max(1, 90_000 - index * 8_000),
        playCount: Math.max(1, 300_000 - index * 24_000),
        albumRank: index < 3 ? index + 1 : null,
        sourceUrl: null,
      })),
      message: rows.length
        ? "Album popularity loaded from Last.fm."
        : "No local album tracks were available to match.",
    } satisfies LastFmAlbumPopularity;
  }
  return commands.getLastfmAlbumPopularity(artistId,
    albumId).then(completed);
}

export async function getLastFmRelatedAlbums(
  albumId: string,
  forceRefresh = false,
): Promise<LastFmRelatedAlbums> {
  if (!isTauriRuntime()) {
    const source = mockRows.find((row) => row.albumId === albumId);
    const localAlbums = Array.from(
      new Map(
        mockRows
          .filter((row) => row.albumId !== albumId && row.album)
          .map((row) => [row.albumId, row]),
      ).values(),
    ).slice(0, 8);
    const sourceGenre = source?.canonicalGenre?.trim() || "alternative";
    const missingAlbums = [
      { artistName: "Tears for Fears", albumTitle: "Songs from the Big Chair" },
      { artistName: "Simple Minds", albumTitle: "Once Upon a Time" },
    ];
    const albums = [
      ...localAlbums.map((album, index) => ({
        rank: index + 1,
        artistName:
          album.albumArtistDisplay ?? album.displayArtist ?? "Unknown Artist",
        artistMbid: null,
        albumTitle: album.album ?? "Untitled album",
        albumMbid: null,
        sourceUrl:
          "https://www.last.fm/music/" +
          encodeURIComponent(
            album.albumArtistDisplay ?? album.displayArtist ?? "Unknown Artist",
          ) +
          "/" +
          encodeURIComponent(album.album ?? "Untitled album"),
        sharedTags: [sourceGenre, index % 2 === 0 ? "1980s" : "pop rock"],
        artistSimilarity: index % 2 === 0 ? 0.74 - index * 0.03 : null,
        localAlbumId: album.albumId,
        localAlbumArtist:
          album.albumArtistDisplay ?? album.displayArtist ?? "Unknown Artist",
        localAlbumTitle: album.album ?? "Untitled album",
        localYear: album.year,
        localCoverPath: album.coverPath,
        localCoverMimeType: album.coverMimeType,
      })),
      ...missingAlbums.map((album, index) => ({
        rank: localAlbums.length + index + 1,
        artistName: album.artistName,
        artistMbid: null,
        albumTitle: album.albumTitle,
        albumMbid: null,
        sourceUrl:
          "https://www.last.fm/music/" +
          encodeURIComponent(album.artistName) +
          "/" +
          encodeURIComponent(album.albumTitle),
        sharedTags: [sourceGenre, "1980s"],
        artistSimilarity: 0.66 - index * 0.05,
        localAlbumId: null,
        localAlbumArtist: null,
        localAlbumTitle: null,
        localYear: null,
        localCoverPath: null,
        localCoverMimeType: null,
      })),
    ];
    const albumArtist =
      source?.albumArtistDisplay ?? source?.displayArtist ?? "Unknown Artist";
    const albumTitle = source?.album ?? "Untitled album";
    return {
      albumId,
      albumArtist,
      albumTitle,
      sourceUrl:
        "https://www.last.fm/music/" +
        encodeURIComponent(albumArtist) +
        "/" +
        encodeURIComponent(albumTitle),
      sourceTags: [sourceGenre, "1980s", "pop rock"],
      fetchedAt: new Date().toISOString(),
      cached: !forceRefresh,
      stale: false,
      albums,
      message: `Showing ${albums.length} related albums; ${localAlbums.length} are in this library.`,
    } satisfies LastFmRelatedAlbums;
  }
  return commands.getLastfmRelatedAlbums(albumId,
    forceRefresh).then(completed);
}

export async function getArtistImageUrl(artistId: string, size: ThumbnailSize = 300): Promise<string | null> {
  return artworkUrl("artist", artistId, size);
}

export async function selectDeemixDownloadDirectory(defaultPath?: string): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return selectDirectory(defaultPath);
}

const soulseekPreviewProfile: SoulseekConnectionProfile = {
  username: "",
  serverHost: "server.slsknet.org",
  serverPort: 2242,
  downloadDirectory: "C:\\Users\\Music\\Downloads\\Soulseek",
  rememberPassword: true,
  autoConnect: true,
};

export async function getSoulseekConnection(): Promise<SoulseekConnectionBootstrap> {
  if (!isTauriRuntime()) {
    return {
      profile: null,
      suggestedProfile: soulseekPreviewProfile,
      hasPassword: false,
      snapshot: {
        state: "unconfigured",
        username: null,
        server: null,
        message: "Add your Soulseek account to get started.",
        attempt: 0,
        connectedAtMs: null,
        retryInSeconds: null,
        updatedAtMs: Date.now(),
      },
      diagnosticsPath: "Preview runtime",
      diagnostics: [],
      searchNetwork: {
        state: "offline",
        message: "Preview runtime",
        branchLevel: null,
        searchesReceived: 0,
        searchesMatched: 0,
        searchesAnswered: 0,
        searchesIgnored: 0,
        updatedAtMs: Date.now(),
      },
    } satisfies SoulseekConnectionBootstrap;
  }
  return commands.connectionBootstrap();
}

export async function saveSoulseekConnection(
  profile: SoulseekConnectionProfile,
  password: string | null,
): Promise<SoulseekConnectionBootstrap> {
  if (!isTauriRuntime()) {
    return {
      profile,
      suggestedProfile: soulseekPreviewProfile,
      hasPassword: Boolean(password),
      snapshot: {
        state: "offline",
        username: profile.username,
        server: `${profile.serverHost}:${profile.serverPort}`,
        message: "Ready to connect.",
        attempt: 0,
        connectedAtMs: null,
        retryInSeconds: null,
        updatedAtMs: Date.now(),
      },
      diagnosticsPath: "Preview runtime",
      diagnostics: [],
      searchNetwork: {
        state: "offline",
        message: "Preview runtime",
        branchLevel: null,
        searchesReceived: 0,
        searchesMatched: 0,
        searchesAnswered: 0,
        searchesIgnored: 0,
        updatedAtMs: Date.now(),
      },
    } satisfies SoulseekConnectionBootstrap;
  }
  return commands.connectionSaveProfile({ profile, password });
}

export async function connectSoulseek(): Promise<SoulseekConnectionSnapshot> {
  if (!isTauriRuntime()) {
    return {
      state: "online",
      username: "preview-listener",
      server: "server.slsknet.org:2242",
      message: "Connected to Soulseek.",
      attempt: 1,
      connectedAtMs: Date.now(),
      retryInSeconds: null,
      updatedAtMs: Date.now(),
    } satisfies SoulseekConnectionSnapshot;
  }
  return commands.connectionConnect();
}

export async function disconnectSoulseek(): Promise<SoulseekConnectionSnapshot> {
  if (!isTauriRuntime()) {
    return {
      state: "offline",
      username: "preview-listener",
      server: "server.slsknet.org:2242",
      message: "Ready to connect.",
      attempt: 0,
      connectedAtMs: null,
      retryInSeconds: null,
      updatedAtMs: Date.now(),
    } satisfies SoulseekConnectionSnapshot;
  }
  return commands.connectionDisconnect();
}

export async function resetSoulseekConnection(): Promise<SoulseekConnectionBootstrap> {
  if (!isTauriRuntime()) return getSoulseekConnection();
  return commands.connectionReset();
}

export async function selectSoulseekDownloadDirectory(defaultPath?: string): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  return selectDirectory(defaultPath, "Choose Soulseek download folder");
}

export async function selectSoulseekShareDirectory(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  return selectDirectory(undefined, "Choose a music folder to share on Soulseek");
}

const emptySoulseekShares = (): SoulseekLocalShares => ({
  roots: [],
  uploadSlots: 1,
  scanning: false,
  totalFileCount: 0,
  totalDirectoryCount: 0,
  totalSizeBytes: 0,
  lastScanAtMs: null,
});

export async function getSoulseekLocalShares(): Promise<SoulseekLocalShares> {
  if (!isTauriRuntime()) return emptySoulseekShares();
  return commands.localSharesSnapshot();
}

export async function addSoulseekLocalShare(path: string): Promise<SoulseekLocalShares> {
  if (!isTauriRuntime()) return emptySoulseekShares();
  return commands.localSharesAdd(path);
}

export async function removeSoulseekLocalShare(id: string): Promise<SoulseekLocalShares> {
  if (!isTauriRuntime()) return emptySoulseekShares();
  return commands.localSharesRemove(id);
}

export async function setSoulseekLocalShareEnabled(id: string, enabled: boolean): Promise<SoulseekLocalShares> {
  if (!isTauriRuntime()) return emptySoulseekShares();
  return commands.localSharesSetEnabled(id, enabled);
}

export async function rescanSoulseekLocalShares(): Promise<SoulseekLocalShares> {
  if (!isTauriRuntime()) return emptySoulseekShares();
  return commands.localSharesRescan();
}

export async function setSoulseekUploadSlots(uploadSlots: number): Promise<SoulseekLocalShares> {
  if (!isTauriRuntime()) return emptySoulseekShares();
  return commands.localSharesSetUploadSlots(uploadSlots);
}

export async function searchSoulseekAlbum(
  input: SoulseekAlbumSearchRequest,
): Promise<SoulseekAlbumSearchResponse> {
  const query = `${input.artist} ${input.title}`.trim();
  if (!isTauriRuntime()) {
    const folder = `Music\\${input.artist}\\${input.title}${input.year ? ` (${input.year})` : ""}`;
    const results = Array.from({ length: 10 }, (_, index) => ({
      id: `preview-${index + 1}`,
      token: 1,
      username: "lossless-listener",
      filename: `${folder}\\${String(index + 1).padStart(2, "0")} - Track ${index + 1}.flac`,
      sizeBytes: 31_000_000 + index * 420_000,
      extension: "flac",
      bitrate: 950,
      durationSeconds: 220 + index,
      vbr: false,
      sampleRate: 44_100,
      bitDepth: 16,
      slotFree: true,
      averageSpeed: 5_500_000,
      queueLength: 0,
      isPrivate: false,
    })) satisfies SoulseekSearchResult[];
    return {
      query,
      snapshot: {
        state: "completed",
        token: 1,
        clientId: "wishlist-preview",
        query,
        resultCount: results.length,
        peerCount: 1,
        message: "Found 10 files from 1 person.",
        startedAtMs: Date.now() - 500,
        finishedAtMs: Date.now(),
      },
      results,
      searchedAt: new Date().toISOString(),
    } satisfies SoulseekAlbumSearchResponse;
  }

  const clientId = createSoulseekSearchClientId();
  return new Promise<SoulseekAlbumSearchResponse>(async (resolve, reject) => {
    const results = new Map<string, SoulseekSearchResult>();
    let settled = false;
    let unlisten: UnlistenFn | undefined;
    const finish = (
      snapshot: SoulseekSearchEvent["snapshot"],
      failure?: string,
    ) => {
      if (settled) return;
      settled = true;
      window.clearTimeout(timeout);
      unlisten?.();
      void (commands.searchClose(clientId)).catch(() => undefined);
      if (failure) {
        reject(new Error(failure));
      } else {
        resolve({
          query,
          snapshot,
          results: [...results.values()],
          searchedAt: new Date().toISOString(),
        });
      }
    };
    const timeout = window.setTimeout(() => {
      void commands.searchStop(clientId).catch(() => undefined);
      finish(
        {
          state: "error",
          token: null,
          clientId,
          query,
          resultCount: results.size,
          peerCount: 0,
          message: "Soulseek search timed out.",
          startedAtMs: null,
          finishedAtMs: Date.now(),
        },
        "Soulseek search timed out.",
      );
    }, 25_000);

    try {
      unlisten = await events.musicLibrarySoulseekSearch.listen((event) => {
        const payload = event.payload;
        if (payload.snapshot.clientId !== clientId) return;
        for (const result of payload.results) results.set(result.id, result);
        if (payload.event === "completed" || payload.event === "stopped") {
          finish(payload.snapshot);
        } else if (payload.event === "error") {
          finish(payload.snapshot, payload.snapshot.message);
        }
        });
      await commands.searchStart(clientId, query);
    } catch (error) {
      finish(
        {
          state: "error",
          token: null,
          clientId,
          query,
          resultCount: results.size,
          peerCount: 0,
          message: error instanceof Error ? error.message : String(error),
          startedAtMs: null,
          finishedAtMs: Date.now(),
        },
        error instanceof Error ? error.message : String(error),
      );
    }
  });
}

let mockSoulseekTransfers: SoulseekTransfer[] = [];
let mockSoulseekReleaseSequence = 0;
const mockSoulseekTransferHandlers = new Set<
  (snapshot: SoulseekTransferQueue) => void
>();

function mockSoulseekTransferSnapshot() {
  return {
    transfers: mockSoulseekTransfers,
    activeCount: mockSoulseekTransfers.filter((transfer) =>
      ["requesting", "remotelyQueued", "connecting", "downloading"].includes(
        transfer.status,
      ),
    ).length,
    maxConcurrentDownloads: 3,
    relaySuggestionMinutes: 10,
    soundcheckEnabled: true,
    safetyState: "running",
  } satisfies SoulseekTransferQueue;
}

function publishMockSoulseekTransfers() {
  const snapshot = mockSoulseekTransferSnapshot();
  for (const handler of mockSoulseekTransferHandlers) handler(snapshot);
  return snapshot;
}

export async function getSoulseekTransfers(): Promise<SoulseekTransferQueue> {
  if (!isTauriRuntime()) return mockSoulseekTransferSnapshot();
  return commands.transfersSnapshot();
}

export async function clearCompletedSoulseekTransfers(): Promise<SoulseekTransferQueue> {
  if (!isTauriRuntime()) {
    const completedReleaseIds = new Set(
      mockSoulseekTransfers
        .map((transfer) => transfer.releaseId)
        .filter((releaseId): releaseId is string => Boolean(releaseId))
        .filter((releaseId) =>
          mockSoulseekTransfers
            .filter((transfer) => transfer.releaseId === releaseId)
            .every((transfer) => transfer.status === "completed"),
        ),
    );
    mockSoulseekTransfers = mockSoulseekTransfers.filter((transfer) =>
      transfer.releaseId
        ? !completedReleaseIds.has(transfer.releaseId)
        : transfer.status !== "completed",
    );
    return publishMockSoulseekTransfers();
  }
  return commands.transferClearCompleted();
}

export async function enqueueSoulseekRelease(input: SoulseekReleaseDownloadRequest): Promise<SoulseekTransferQueue> {
  if (!isTauriRuntime()) {
    const now = Date.now();
    const releaseId = `preview-release-${now}-${++mockSoulseekReleaseSequence}`;
    const fileCount = input.files.length;
    mockSoulseekTransfers = [
      ...mockSoulseekTransfers,
      ...input.files.map(
        (file, index) =>
          ({
            id: `${releaseId}-${index + 1}`,
            releaseId,
            releaseTitle: input.title,
            releaseFolder: `Preview\\${input.title}`,
            fileIndex: index + 1,
            fileCount,
            expectedTrackCount: input.expectedTrackCount,
            releaseGroupId: input.releaseGroupId,
            title: file.title,
            username: input.username,
            remoteFilename: file.remoteFilename,
            sizeBytes: file.sizeBytes,
            transferredBytes: 0,
            speedBytesPerSecond: 0,
            etaSeconds: null,
            status: "queued",
            queuePosition: null,
            localPath: `Preview\\${input.title}\\${file.title}`,
            error: null,
            createdAtMs: now + index,
            updatedAtMs: now,
          }) satisfies SoulseekTransfer,
      ),
    ];
    const queuedSnapshot = publishMockSoulseekTransfers();
    window.setTimeout(() => {
      mockSoulseekTransfers = mockSoulseekTransfers.map((transfer) => {
        if (transfer.releaseId !== releaseId) return transfer;
        if (transfer.fileIndex === 1) {
          return {
            ...transfer,
            status: "completed",
            transferredBytes: transfer.sizeBytes,
            updatedAtMs: Date.now(),
          };
        }
        if (transfer.fileIndex === 2) {
          return {
            ...transfer,
            status: "downloading",
            transferredBytes: Math.round(transfer.sizeBytes * 0.4),
            speedBytesPerSecond: 2_500_000,
            etaSeconds: 45,
            updatedAtMs: Date.now(),
          };
        }
        return transfer;
      });
      publishMockSoulseekTransfers();
    }, 700);
    return queuedSnapshot;
  }
  return commands.transferEnqueueRelease(input);
}

export async function getSoulseekUploads(): Promise<SoulseekUploadQueue> {
  if (!isTauriRuntime()) {
    return {
      uploads: [],
      activeCount: 0,
      queuedCount: 0,
      sessionUploadedBytes: 0,
    } satisfies SoulseekUploadQueue;
  }
  return commands.uploadsSnapshot();
}

const mockUsenetProfile = {
  prowlarrUrl: "http://127.0.0.1:9696",
  newsHost: "news.newsgroup.ninja",
  newsPort: 563,
  useTls: true,
  username: "",
  downloadDirectory: "C:\\Users\\Music\\Downloads\\Usenet",
  connections: 8,
};

let mockUsenetQueue: UsenetTransferQueue = { transfers: [], activeCount: 0 };
const mockUsenetTransferHandlers = new Set<
  (queue: UsenetTransferQueue) => void
>();

export async function getUsenetBootstrap(): Promise<UsenetBootstrap> {
  if (!isTauriRuntime()) {
    return {
      profile: mockUsenetProfile,
      hasProwlarrApiKey: false,
      hasNewsPassword: false,
      extractorPath: null,
      par2Path: null,
    } satisfies UsenetBootstrap;
  }
  return commands.usenetBootstrap();
}

export async function saveUsenetProfile(input: SaveUsenetProfileRequest): Promise<UsenetBootstrap> {
  if (!isTauriRuntime()) {
    Object.assign(mockUsenetProfile, input.profile);
    return {
      profile: mockUsenetProfile,
      hasProwlarrApiKey: Boolean(input.prowlarrApiKey),
      hasNewsPassword: Boolean(input.newsPassword),
      extractorPath: null,
      par2Path: null,
    } satisfies UsenetBootstrap;
  }
  return commands.usenetSaveProfile(input);
}

export async function resetUsenet(): Promise<UsenetBootstrap> {
  if (!isTauriRuntime()) {
    return {
      profile: mockUsenetProfile,
      hasProwlarrApiKey: false,
      hasNewsPassword: false,
      extractorPath: null,
      par2Path: null,
    } satisfies UsenetBootstrap;
  }
  return commands.usenetReset();
}

export async function testUsenetConnections(): Promise<UsenetConnectionTest> {
  if (!isTauriRuntime()) {
    return {
      prowlarrVersion: "preview",
      newsServer: `${mockUsenetProfile.newsHost}:${mockUsenetProfile.newsPort}`,
      extractorPath: null,
      par2Path: null,
      message: "Desktop runtime required for a live connection test.",
    } satisfies UsenetConnectionTest;
  }
  return commands.usenetTestConnections();
}

export async function selectUsenetDownloadDirectory(defaultPath?: string): Promise<string | null> {
  return selectDirectory(defaultPath, "Choose Usenet download folder");
}

export async function searchUsenet(input: UsenetSearchRequest): Promise<UsenetSearchResponse> {
  if (!isTauriRuntime()) {
    return {
      query: `${input.artist} ${input.title}`.trim(),
      results: [],
      searchedAt: new Date().toISOString(),
    } satisfies UsenetSearchResponse;
  }
  return commands.usenetSearch(input);
}

export async function getUsenetTransfers(): Promise<UsenetTransferQueue> {
  if (!isTauriRuntime()) return mockUsenetQueue;
  return commands.usenetTransfersSnapshot();
}

export async function enqueueUsenetDownload(input: UsenetDownloadRequest): Promise<UsenetTransferQueue> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    mockUsenetQueue = {
      activeCount: 0,
      transfers: [
        ...mockUsenetQueue.transfers,
        {
          id: `preview-usenet-${Date.now()}`,
          guid: input.guid,
          title: input.title,
          indexer: input.indexer,
          status: "completed",
          progressPercent: 100,
          downloadedBytes: input.sizeBytes,
          totalBytes: input.sizeBytes,
          message: "Preview download completed",
          destinationPath: `${mockUsenetProfile.downloadDirectory}\\${input.expectedArtist} - ${input.expectedAlbum}`,
          error: null,
          releaseGroupId: input.releaseGroupId,
          createdAt: now,
          updatedAt: now,
        },
      ],
    };
    mockUsenetTransferHandlers.forEach((handler) => handler(mockUsenetQueue));
    return mockUsenetQueue;
  }
  return commands.usenetEnqueueDownload(input);
}

export async function clearCompletedUsenetTransfers(): Promise<UsenetTransferQueue> {
  if (!isTauriRuntime()) {
    mockUsenetQueue = { transfers: [], activeCount: 0 };
    mockUsenetTransferHandlers.forEach((handler) => handler(mockUsenetQueue));
    return mockUsenetQueue;
  }
  return commands.usenetClearCompleted();
}

export async function compileNaturalLanguageQuery(input: AiCompileRequest): Promise<AiCompiledQuery> {
  if (!isTauriRuntime()) {
    throw new Error("Natural-language queries require the Tauri desktop app.");
  }

  return commands.compileNaturalLanguageQuery(input).then(completed);
}

export async function askCurrentView(input: AiCurrentViewQuestion): Promise<AiCurrentViewAnswer> {
  if (!isTauriRuntime()) {
    const preview = await searchLibrary({
      ...input.request,
      offset: 0,
      limit: Math.min(input.request.limit, 50),
    });
    const artistCounts = new Map<string, number>();
    for (const row of preview.rows) {
      const artist =
        (input.request.view === "tracks"
          ? row.displayArtist || row.albumArtistDisplay
          : row.albumArtistDisplay) || "Unknown";
      artistCounts.set(artist, (artistCounts.get(artist) ?? 0) + 1);
    }
    const topArtist = [...artistCounts.entries()].sort(
      (left, right) => right[1] - left[1] || left[0].localeCompare(right[0]),
    )[0];
    const noun = input.request.view === "tracks" ? "tracks" : "albums";
    const artistSummary = topArtist
      ? ` The most frequent artist in the inspected preview rows is ${topArtist[0]} (${topArtist[1]}).`
      : "";
    return {
      answer: `This filtered view contains ${preview.total.toLocaleString()} ${noun}.${artistSummary}`,
      view: input.request.view,
      matchingRows: preview.total,
      analysisCount: 2,
      namedRowsShared: 0,
      model: "gpt-6-luna",
      usage: {
        inputTokens: null,
        cachedInputTokens: null,
        outputTokens: null,
      },
    } satisfies AiCurrentViewAnswer;
  }

  return commands.askCurrentView(input);
}

export async function researchMusic(input: AiMusicResearchRequest): Promise<AiMusicResearchAnswer> {
  if (!isTauriRuntime()) {
    const context = input.context.selectedLabel
      ? `${input.context.selectedLabel}${input.context.selectedSubtitle ? ` — ${input.context.selectedSubtitle}` : ""}`
      : "the wider music question";
    return {
      answer: [
        "## Preview research finding",
        "",
        `This is a **Markdown preview** about ${context}. In the desktop app, Luna can search the web and, when relevant, inspect a small bounded slice of the selected local album, artist, or genre.`,
        "",
        "- Web-supported music research",
        "- Bounded local-library context when requested",
        "- Exact local snapshots for later reopening",
        "",
        `> Your question: ${input.question.trim()}`,
      ].join("\n"),
      sources: [
        {
          title: "OpenAI web search documentation",
          url: "https://developers.openai.com/api/docs/guides/tools-web-search",
        },
      ],
      model: "gpt-6-luna",
      usage: {
        inputTokens: null,
        cachedInputTokens: null,
        outputTokens: null,
      },
      usedWebSearch: true,
      localInspectionCount: input.context.selectedEntityId ? 1 : 0,
    } satisfies AiMusicResearchAnswer;
  }

  return commands.researchMusic(input);
}

export async function analyzeLibrary(input: AiLibraryAnalysisRequest): Promise<AiLibraryAnalysis> {
  if (!isTauriRuntime()) {
    const albumTotal = mockStatistics.overview.albumCount;
    const unrated = mockStatistics.ratingProgress.unratedAlbums;
    const ratingCoverage = (mockStatistics.healthScore.ratingCoverage ?? 0) * 100;
    const genre = mockStatistics.genreProgress[0];
    const lensSummary = {
      overview: `The preview library contains ${albumTotal.toLocaleString()} albums and ${mockStatistics.overview.trackCount.toLocaleString()} tracks.`,
      ratingBacklog: `${unrated.toLocaleString()} albums remain unrated, while track rating coverage is ${ratingCoverage.toFixed(1)}%.`,
      tasteProfile: `${mockStatistics.lovedTracks.lovedTracks.toLocaleString()} tracks are marked loved${genre ? `, with ${genre.genre} the largest preview genre` : ""}.`,
      catalogBalance: `${mockStatistics.libraryShape.mostRepresentedDecade ?? "The leading decade"}s is the most represented decade in the preview profile.`,
      metadataHealth: `The preview library health score is ${(mockStatistics.healthScore.score ?? 0).toFixed(1)}%.`,
    }[input.lens];
    return {
      lens: input.lens,
      headline: "A compact profile with a clear next step",
      summary: lensSummary,
      findings: [
        {
          title: "Rating coverage is the main opportunity",
          evidence: `${unrated.toLocaleString()} albums are unrated and track coverage is ${ratingCoverage.toFixed(1)}%.`,
          interpretation:
            "A focused rating pass would improve both completion and the quality of later taste comparisons.",
        },
        {
          title: "The catalog has a visible center of gravity",
          evidence: `${mockStatistics.libraryShape.mostRepresentedDecade ?? 1980}s contains ${mockStatistics.libraryShape.mostRepresentedDecadeAlbums.toLocaleString()} albums.`,
          interpretation:
            "Compare that decade with a smaller adjacent decade to distinguish collection size from preference.",
        },
      ],
      nextQuestions: [
        "Which genres contain the largest unrated backlog?",
        "How concentrated is the catalog by decade?",
      ],
      profileSections: ["overview", "ratingProgress"],
      aggregatePointsShared: 17,
      model: "gpt-6-luna",
      usage: {
        inputTokens: null,
        cachedInputTokens: null,
        outputTokens: null,
      },
    } satisfies AiLibraryAnalysis;
  }

  return commands.analyzeLibrary(input);
}

export async function listAiSnapshots(kind?: AiSnapshotKind): Promise<AiSnapshot[]> {
  if (!isTauriRuntime()) {
    return mockAiSnapshots.filter(
      (snapshot) => kind == null || snapshot.content.kind === kind,
    ) satisfies AiSnapshot[];
  }

  return commands.listAiSnapshots(kind ?? null).then(completed);
}

export async function saveAiSnapshot(input: SaveAiSnapshotRequest): Promise<AiSnapshot> {
  if (!isTauriRuntime()) {
    const nextId =
      mockAiSnapshots.reduce(
        (largest, snapshot) => Math.max(largest, snapshot.id),
        0,
      ) + 1;
    const saved = {
      id: nextId,
      title: input.title,
      content: input.content,
      libraryImportRunId: mockStatus.lastImport?.id ?? null,
      libraryImportedAt: mockStatus.lastImport?.completedAt ?? null,
      libraryAlbumCount: mockStatus.albumCount,
      libraryTrackCount: mockStatus.trackCount,
      createdAt: new Date().toISOString(),
    } satisfies AiSnapshot;
    setMockAiSnapshots([saved, ...mockAiSnapshots]);
    return saved;
  }

  return commands.saveAiSnapshot(input).then(completed);
}

export async function deleteAiSnapshot(id: number): Promise<void> {
  if (!isTauriRuntime()) {
    setMockAiSnapshots(
      mockAiSnapshots.filter((snapshot) => snapshot.id !== id),
    );
    return;
  }

  await commands.deleteAiSnapshot(id);
}

export async function exportAiMarkdown(input: AiMarkdownExportRequest): Promise<ExportResult> {
  if (!isTauriRuntime()) {
    return finalizeExport({
      path: `C:\\Music Library\\exports\\music-library-ai-${input.title
        .trim()
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, "-")
        .replace(/^-|-$/g, "") || "research"}-preview.md`,
      format: "md",
      rowCount: input.markdown.split(/\r?\n/).length,
    } satisfies RawExportResult);
  }

  return finalizeExport(
    await commands.exportAiMarkdown(input),
  );
}

export async function buildPlaylist(input: AiPlaylistBuildRequest): Promise<AiPlaylist> {
  if (!isTauriRuntime()) {
    const request = input.sourceRequest
      ? normalizeBrowseRequestForClient({
          ...input.sourceRequest,
          view: "tracks",
          offset: 0,
        })
      : createRequest("tracks");
    request.view = "tracks";
    request.sort = { field: "trackRating", direction: "desc" };
    request.limit = 200;
    const sourceRows = input.sourceRequest
      ? (await searchLibrary(request)).rows
      : mockRows;
    const tracks = sourceRows
      .filter((row) => row.trackId != null)
      .map((row) => ({
        trackId: row.trackId!,
        albumId: row.albumId,
        album: row.album,
        albumArtist: row.albumArtistDisplay,
        displayArtist: row.displayArtist,
        title: row.title,
        genre: row.canonicalGenre,
        year: row.year,
        seconds: row.trackSeconds ?? 0,
        rating: row.normalizedRating,
        loved: row.love?.trim().toLowerCase() === "l",
        filePath: row.filePath,
        filename: row.filename,
      }));
    const prompt = input.prompt.trim();
    const strategy = /discover|surpris|deep cut/i.test(prompt)
      ? "discovery"
      : /random|shuffle/i.test(prompt)
        ? "random"
        : "variety";
    return {
      prompt,
      name: "Luna preview mix",
      description:
        "A varied local-library sequence shaped from the request, with repeat caps applied.",
      request,
      mixtape: null,
      strategy,
      targetTrackCount: 12,
      targetMinutes: 45,
      maxTracksPerArtist: 2,
      maxTracksPerAlbum: 1,
      model: "gpt-6-luna",
      usage: {
        inputTokens: null,
        cachedInputTokens: null,
        outputTokens: null,
      },
      matchingTrackCount: tracks.length,
      candidateCount: tracks.length,
      totalSeconds: tracks.reduce((total, track) => total + track.seconds, 0),
      tracks,
    } satisfies AiPlaylist;
  }

  return commands.buildPlaylist(input).then(completed);
}

export async function listSavedPlaylists(): Promise<SavedPlaylist[]> {
  if (!isTauriRuntime()) {
    return mockSavedPlaylists;
  }
  return commands.listSavedPlaylists().then(completed);
}

let savedSmartRefresh: Promise<SavedPlaylist[]> | null = null;

export function refreshSavedSmartPlaylists(): Promise<SavedPlaylist[]> {
  // Focus events and remounts share an outstanding evaluation instead of
  // starting another full catalog scan.
  if (savedSmartRefresh) return savedSmartRefresh;
  savedSmartRefresh = (isTauriRuntime()
    ? commands.refreshSavedSmartPlaylists().then(completed)
    : listSavedPlaylists()).finally(() => { savedSmartRefresh = null; });
  return savedSmartRefresh;
}

export async function saveSmartPlaylist(input: import("./bindings").SaveSmartPlaylistRequest): Promise<SavedPlaylist> {
  if (isTauriRuntime()) return commands.saveSmartPlaylist(input).then(completed);
  if (input.settings.sonic || input.settings.soundDescription) throw new Error("Sonic Smart evaluation requires Music Library desktop and saved audio analysis.");
  const draft = await buildPlaylist({ prompt: input.name, sourceRequest: input.request as BrowseRequest });
  const saved = await savePlaylist({ id: input.id ?? null, expectedUpdatedAt: input.expectedUpdatedAt ?? null, name: input.name, playlist: { ...draft, request: input.request as BrowseRequest, smartSettings: { ...input.settings, sonic: null, soundDescription: null } } });
  return setPlaylistAutomation({ id: saved.id, smart: true });
}

export async function savePlaylist(input: SavePlaylistRequest): Promise<SavedPlaylist> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const existing = input.id == null
      ? null
      : mockSavedPlaylists.find((playlist) => playlist.id === input.id) ?? null;
    if (input.id != null && (!existing || input.expectedUpdatedAt !== existing.updatedAt)) throw new Error("This playlist changed in another app. Reopen it before updating the saved order");
    const saved = {
      id:
        existing?.id ??
        mockSavedPlaylists.reduce(
          (largest, playlist) => Math.max(largest, playlist.id),
          0,
        ) + 1,
      name: input.name.trim(),
      playlist: input.playlist,
      libraryImportRunId: mockStatus.lastImport?.id ?? null,
      libraryImportedAt: mockStatus.lastImport?.completedAt ?? null,
      libraryAlbumCount: mockStatus.albumCount,
      libraryTrackCount: mockStatus.trackCount,
      createdAt: existing?.createdAt ?? now,
      updatedAt: now,
      automation: existing?.automation ?? emptyPlaylistAutomation(),
    } satisfies SavedPlaylist;
    mockSavedPlaylists = [
      saved,
      ...mockSavedPlaylists.filter((playlist) => playlist.id !== saved.id),
    ];
    return saved;
  }
  return commands.savePlaylist(input).then(completed);
}

export async function deleteSavedPlaylist(id: number): Promise<void> {
  if (!isTauriRuntime()) {
    mockSavedPlaylists = mockSavedPlaylists.filter(
      (playlist) => playlist.id !== id,
    );
    return;
  }
  await commands.deleteSavedPlaylist(id);
}

export async function getJevKeyStatus(): Promise<AiKeyStatus> {
  if (!isTauriRuntime()) return { configured: false, source: "none", model: "typesafe/jev-1.13" };
  return commands.getJevKeyStatus();
}

export async function saveOpenRouterApiKey(apiKey: string): Promise<AiKeyStatus> {
  if (!isTauriRuntime()) throw new Error("Secure key storage requires the desktop app.");
  return commands.saveOpenrouterApiKey(apiKey);
}

export async function deleteOpenRouterApiKey(): Promise<AiKeyStatus> {
  if (!isTauriRuntime()) throw new Error("Secure key storage requires the desktop app.");
  return commands.deleteOpenrouterApiKey();
}

export async function testJevConnection(): Promise<AiConnectionTest> {
  if (!isTauriRuntime()) throw new Error("Jev connection testing requires the desktop app.");
  return commands.testJevConnection();
}

export async function scoreMixtapeCandidates(input: {
  tracks: import("./types").AiPlaylistTrack[];
  briefs: [string, string];
  notes: Record<string, string>;
}): Promise<import("./mixtape").JevResult> {
  if (!isTauriRuntime()) throw new Error("Jev scoring requires the desktop app and an OpenRouter key in Settings → AI. Build locally to preview this workflow.");
  return commands.scoreMixtapeCandidates(input);
}

export async function setPlaylistAutomation(
  input: SetPlaylistAutomationRequest,
): Promise<SavedPlaylist> {
  if (!isTauriRuntime()) {
    const index = mockSavedPlaylists.findIndex(
      (playlist) => playlist.id === input.id,
    );
    if (index < 0) {
      throw new Error(`Saved playlist ${input.id} was not found.`);
    }
    const existing = mockSavedPlaylists[index];
    const updated: SavedPlaylist = {
      ...existing,
      updatedAt: new Date().toISOString(),
      automation: {
        ...existing.automation,
        smart: input.smart,
        lastError: null,
        desiredCount: input.smart ? existing.playlist.matchingTrackCount : 0,
      },
    };
    mockSavedPlaylists = mockSavedPlaylists.map((playlist) =>
      playlist.id === input.id ? updated : playlist,
    );
    return updated;
  }
  return commands.setPlaylistAutomation(input).then(completed);
}

export async function refreshSmartPlaylist(id: number): Promise<SmartPlaylistRefreshResult> {
  if (!isTauriRuntime()) {
    const playlist = mockSavedPlaylists.find((item) => item.id === id);
    if (!playlist) {
      throw new Error(`Saved playlist ${id} was not found.`);
    }
    const refreshedAt = new Date().toISOString();
    const updated: SavedPlaylist = {
      ...playlist,
      updatedAt: refreshedAt,
      automation: {
        ...playlist.automation,
        lastEvaluatedAt: refreshedAt,
        desiredCount: playlist.playlist.matchingTrackCount,
      },
    };
    mockSavedPlaylists = mockSavedPlaylists.map((item) =>
      item.id === id ? updated : item,
    );
    return {
      playlist: updated,
      desiredCount: updated.automation.desiredCount,
      previewCount: updated.playlist.tracks.length,
      refreshedAt,
    } satisfies SmartPlaylistRefreshResult;
  }
  return commands.refreshSmartPlaylist(id).then(completed);
}

const previewExternalCatalog: Record<
  ExternalDiscoveryEntity,
  Array<[string, string, string]>
> = {
  artist: [
    ["Porcupine Tree", "On the Sunday of Life…", "b9d134dd-2e7c-4ccc-9a26-81cb9c8d4d7a"],
    ["The Cardigans", "Emmerdale", "0a03e7c3-63e6-4db2-902c-438c1f7241c0"],
    ["Kyuss", "Blues for the Red Sun", "bd53f61e-ade8-4151-9a31-8b8b7d41a1c3"],
    ["Morphine", "Good", "13e28215-eae1-4bd4-b7e7-6b4b6b9e81cb"],
    ["The Pharcyde", "Bizarre Ride II the Pharcyde", "647221d0-f45a-4238-8d16-320f1c2f9b46"],
    ["Luna", "Lunapark", "44aa8475-aba2-480b-8a89-a7c9339d1bf8"],
    ["Pavement", "Slanted and Enchanted", "bdea8a47-0c90-4a9a-95c6-a790c9f7bf45"],
    ["Stereolab", "Peng!", "98d2f0ec-3c08-4f52-ac0c-2243b2b0c31a"],
    ["Helmet", "Meantime", "e2b2c4a8-9b9a-44d3-9d4b-97a6a274710b"],
    ["Spiritualized", "Lazer Guided Melodies", "c1fda6fa-2a76-4d6c-bd0c-0e53285c1718"],
  ],
  album: [
    ["Images and Words", "Dream Theater", "8b2acb43-832f-34f5-b372-01b37d368636"],
    ["Automatic for the People", "R.E.M.", "3402eece-7c5c-354b-bf87-a8108912f9a7"],
    ["Copper Blue", "Sugar", "4a51cbcf-878e-3f09-89a3-3e7a6e80623a"],
    ["Dirt", "Alice in Chains", "82822e11-4cb6-39cc-8c4e-791923d62561"],
    ["Dry", "PJ Harvey", "00465433-411a-33e1-aecb-4572f7b14848"],
    ["Selected Ambient Works 85–92", "Aphex Twin", "fdefee02-3886-3b28-b1fd-22664d17b5ed"],
    ["Meantime", "Helmet", "812d8919-04a8-3ae7-a0e4-8afc8157fe2c"],
    ["The Chronic", "Dr. Dre", "0d1868bd-3b30-33c4-8664-55826459c3f9"],
    ["Little Earthquakes", "Tori Amos", "88b6c5e7-4e6c-35b8-a029-6941d15a5535"],
    ["Lazer Guided Melodies", "Spiritualized", "152815ca-8ce5-3e54-9155-0fa16f7d20d1"],
  ],
  song: [
    ["Friday I'm in Love", "The Cure", "083721bb-1f61-4da0-a4f4-baa8d758b516"],
    ["Nuthin' but a ‘G’ Thang", "Dr. Dre", "1d557f61-5f77-499c-bc28-b86f9b03c97c"],
    ["Would?", "Alice in Chains", "8488d5e4-30f2-4f38-8dd8-89a33a2095fb"],
    ["Connected", "Stereo MC's", "c74215e7-7bb5-42e0-9456-f5a05122f2c7"],
    ["Drive", "R.E.M.", "6d4d4032-f476-4e33-aecf-fc51cfe17da7"],
    ["Killing in the Name", "Rage Against the Machine", "c0727b09-0f08-4a42-8aa4-e511e08e6b34"],
    ["Silent Lucidity", "Queensrÿche", "3be10621-7df9-4ecb-8b0b-391577fcf40b"],
    ["Motorcycle Emptiness", "Manic Street Preachers", "d54e2b7e-270d-4e13-9b4a-88448f05a5ad"],
    ["Human Behaviour", "Björk", "485778d2-5edb-4b5d-bf8e-037b979bf8fd"],
    ["Creep", "Radiohead", "ccfdd180-22e5-4dd2-a739-907a40055a27"],
  ],
};

function previewDiscoveryEntity(prompt: string): ExternalDiscoveryEntity {
  if (/\b(song|songs|track|tracks|recording|recordings)\b/i.test(prompt)) {
    return "song";
  }
  if (/\b(album|albums|record|records|lp|lps)\b/i.test(prompt)) {
    return "album";
  }
  return "artist";
}

function previewDiscoveryCount(prompt: string) {
  const match = prompt.match(/\b(\d{1,2})\b/);
  const value = match ? Number(match[1]) : 5;
  return Math.min(25, Math.max(1, value));
}

function previewDiscoveryYears(prompt: string) {
  const exactYear = Number(prompt.match(/\b(?:1\d|20)\d{2}\b/)?.[0] ?? 0);
  if (exactYear) return { year: exactYear, yearFrom: 0, yearTo: 0 };

  const longDecade = Number(prompt.match(/\b((?:1\d|20)\d0)['’]?s\b/i)?.[1] ?? 0);
  const shortDecade = Number(prompt.match(/(?:^|[^\d])['’]?(\d{2})['’]?s\b/i)?.[1] ?? 0);
  const decade = longDecade || (shortDecade ? (shortDecade <= 20 ? 2000 : 1900) + shortDecade : 0);
  return decade
    ? { year: 0, yearFrom: decade, yearTo: decade + 9 }
    : { year: 0, yearFrom: 0, yearTo: 0 };
}

export async function discoverOutsideLibrary(input: { prompt: string }): Promise<ExternalDiscoveryResponse> {
  if (!isTauriRuntime()) {
    const prompt = input.prompt.trim();
    const entity = previewDiscoveryEntity(prompt);
    const count = previewDiscoveryCount(prompt);
    const { year, yearFrom, yearTo } = previewDiscoveryYears(prompt);
    const formedYear =
      entity === "artist" && /\b(formed|founded|started)\b/i.test(prompt);
    const entityLabel = entity === "song" ? "songs" : `${entity}s`;
    const rows = previewExternalCatalog[entity].slice(0, count);
    const path = entity === "album" ? "release-group" : entity === "song" ? "recording" : "artist";
    const items = rows.map(([title, artistOrAnchor, id], index) => ({
      id,
      entity,
      title,
      artist: entity === "artist" ? title : artistOrAnchor,
      anchor: entity === "artist" ? artistOrAnchor : null,
      year: year || (yearFrom ? yearFrom + (index % (yearTo - yearFrom + 1)) : 1992),
      country: null,
      itemType: entity === "artist" ? "Group" : entity === "album" ? "Album" : "Recording",
      tags: [],
      score: 100,
      evidence:
        entity === "artist"
          ? `MusicBrainz verifies the release “${artistOrAnchor}” in ${year || (yearFrom ? yearFrom + index : 1992)}.`
          : `MusicBrainz verifies this ${entity}'s first release in ${year || (yearFrom ? yearFrom + index : 1992)}.`,
      url: `https://musicbrainz.org/${path}/${id}`,
    })) satisfies ExternalDiscoveryItem[];
    const title = `${entityLabel[0].toUpperCase()}${entityLabel.slice(1)} outside my library`;
    return {
      prompt,
      title,
      summary: `${count} verified ${entityLabel}${year ? ` tied to ${year}` : yearFrom ? ` from ${yearFrom}–${yearTo}` : ""}, excluding local-library matches.`,
      plan: {
        prompt,
        entity,
        count,
        year,
        yearFrom,
        yearTo,
        yearMeaning: formedYear ? "formedYear" : "releaseYear",
        genres: /\baor\b/i.test(prompt) ? ["AOR"] : [],
        countries: [],
        keywords: "",
        title,
        summary: `${count} verified ${entityLabel} outside the local library.`,
        model: "gpt-6-luna",
        usage: { inputTokens: null, cachedInputTokens: null, outputTokens: null },
      },
      items,
      source: "MusicBrainz",
      fetchedAt: new Date().toISOString(),
      catalogCandidateCount: Math.min(100, Math.max(25, count * 12)),
      excludedOwnedCount: 3,
      limitations: rows.length < count
        ? [`MusicBrainz returned ${rows.length} unowned results from the bounded candidate set, fewer than the requested ${count}.`]
        : [],
    } satisfies ExternalDiscoveryResponse;
  }
  return commands.discoverOutsideLibrary(input).then(completed);
}

export async function listSavedExternalDiscoveries(): Promise<SavedExternalDiscovery[]> {
  if (!isTauriRuntime()) return mockSavedExternalDiscoveries;
  return commands.listSavedExternalDiscoveries().then(completed);
}

export async function saveExternalDiscovery(input: SaveExternalDiscoveryRequest): Promise<SavedExternalDiscovery> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const existing = input.id == null
      ? null
      : mockSavedExternalDiscoveries.find((saved) => saved.id === input.id) ?? null;
    const saved = {
      id: existing?.id ?? mockSavedExternalDiscoveries.reduce(
        (largest, entry) => Math.max(largest, entry.id),
        0,
      ) + 1,
      name: input.name.trim(),
      response: input.response,
      libraryImportRunId: mockStatus.lastImport?.id ?? null,
      libraryImportedAt: mockStatus.lastImport?.completedAt ?? null,
      libraryAlbumCount: mockStatus.albumCount,
      libraryTrackCount: mockStatus.trackCount,
      createdAt: existing?.createdAt ?? now,
      updatedAt: now,
    } satisfies SavedExternalDiscovery;
    mockSavedExternalDiscoveries = [
      saved,
      ...mockSavedExternalDiscoveries.filter((entry) => entry.id !== saved.id),
    ];
    return saved;
  }
  return commands.saveExternalDiscovery(input).then(completed);
}

export async function deleteSavedExternalDiscovery(id: number): Promise<void> {
  if (!isTauriRuntime()) {
    mockSavedExternalDiscoveries = mockSavedExternalDiscoveries.filter(
      (saved) => saved.id !== id,
    );
    return;
  }
  await commands.deleteSavedExternalDiscovery(id);
}

export async function listWishList(): Promise<WishListResponse> {
  if (!isTauriRuntime()) {
    return {
      items: mockWishListItems,
      autoRemovedCount: 0,
    } satisfies WishListResponse;
  }
  return commands.listWishList();
}

export async function getLibraryCompletion(input: LibraryCompletionRequest | null = null): Promise<LibraryCompletionResponse> {
  if (!isTauriRuntime()) {
    const decidedCandidates = mockLibraryCompletionCandidates.map((candidate) => {
      const decision = mockLibraryCompletionDecisions.get(candidate.id);
      const verification = mockLibraryCompletionVerifications.get(candidate.id);
      const cover = mockLibraryCompletionCovers.get(candidate.id);
      return {
        ...candidate,
        status: decision?.status ?? candidate.status,
        wishListItemId: decision?.wishListItemId ?? candidate.wishListItemId,
        musicbrainzId:
          decision?.musicbrainzId ?? verification?.musicbrainzId ?? candidate.musicbrainzId,
        musicbrainzUrl:
          decision?.musicbrainzUrl ?? verification?.musicbrainzUrl ?? candidate.musicbrainzUrl,
        verificationStatus: verification?.state ?? candidate.verificationStatus,
        verificationProvider:
          verification?.provider ?? candidate.verificationProvider,
        verificationMessage: verification?.message ?? candidate.verificationMessage,
        verificationCheckedAt: verification?.updatedAt ?? candidate.verificationCheckedAt,
        musicbrainzVerificationStatus:
          verification?.musicbrainzVerificationStatus ?? candidate.musicbrainzVerificationStatus,
        musicbrainzVerificationMessage:
          verification?.musicbrainzVerificationMessage ?? candidate.musicbrainzVerificationMessage,
        discogsVerificationStatus:
          verification?.discogsVerificationStatus ?? candidate.discogsVerificationStatus,
        discogsVerificationMessage:
          verification?.discogsVerificationMessage ?? candidate.discogsVerificationMessage,
        discogsMasterId: verification?.discogsMasterId ?? candidate.discogsMasterId,
        discogsUrl: verification?.discogsUrl ?? candidate.discogsUrl,
        coverStatus: cover?.state ?? candidate.coverStatus,
        coverProvider: cover?.provider ?? candidate.coverProvider,
        coverMessage: cover?.message ?? candidate.coverMessage,
        coverCheckedAt: cover?.checkedAt ?? candidate.coverCheckedAt,
      };
    });
    const candidates = decidedCandidates.filter((candidate) =>
      !input || candidate.evidence.some(
        (evidence) =>
          (!input.source || evidence.source === input.source) &&
          (input.decade == null || Math.floor(evidence.firstYear / 10) * 10 === input.decade) &&
          (input.yearFrom == null || evidence.lastYear >= input.yearFrom) &&
          (input.yearTo == null || evidence.firstYear <= input.yearTo),
      ),
    );
    return {
      generatedAt: new Date().toISOString(),
      totalChartAlbums: 2_164,
      totalCandidates: 1_248,
      returnedCandidates: candidates.length,
      truncated: input == null,
      candidates,
      atlas: mockLibraryCompletionAtlas,
    } satisfies LibraryCompletionResponse;
  }
  return commands.getLibraryCompletion(input);
}

function advanceMockLibraryCompletionVerification() {
  const batch = mockLibraryCompletionVerificationStatus.batch;
  if (!batch || batch.state !== "running") return;
  const now = new Date().toISOString();
  let items = mockLibraryCompletionVerificationStatus.recentItems.map((item) => {
    if (item.state !== "checking") return item;
    const useDiscogsFallback = item.candidateId.startsWith("rem\u001f");
    const verified = {
      ...item,
      state: "verified" as const,
      provider: useDiscogsFallback ? "discogs" as const : "musicbrainz" as const,
      message: useDiscogsFallback
        ? "Discogs confirmed one exact master with an accepted key release classified Album and no non-studio markers."
        : "MusicBrainz confirmed a primary Album release group without secondary types and with an official release.",
      musicbrainzId: useDiscogsFallback ? null : `preview-${encodeURIComponent(item.candidateId)}`,
      musicbrainzUrl: useDiscogsFallback ? null : "https://musicbrainz.org/release-group/preview-release-group",
      musicbrainzVerificationStatus: useDiscogsFallback ? "noMatch" as const : "verified" as const,
      musicbrainzVerificationMessage: useDiscogsFallback
        ? "MusicBrainz returned no exact artist and primary Album title match."
        : "MusicBrainz confirmed a primary Album release group without secondary types and with an official release.",
      discogsVerificationStatus: useDiscogsFallback ? "verified" as const : null,
      discogsVerificationMessage: useDiscogsFallback
        ? "Discogs confirmed one exact master with an accepted key release classified Album and no non-studio markers."
        : null,
      discogsMasterId: useDiscogsFallback ? "55555" : null,
      discogsUrl: useDiscogsFallback ? "https://www.discogs.com/master/55555" : null,
      updatedAt: now,
    };
    mockLibraryCompletionVerifications.set(item.candidateId, verified);
    return verified;
  });
  const nextIndex = items.findIndex((item) => item.state === "queued");
  if (nextIndex >= 0) {
    items = items.map((item, index) =>
      index === nextIndex ? { ...item, state: "checking" as const, updatedAt: now } : item,
    );
  }
  const queuedCount = items.filter((item) => item.state === "queued").length;
  const checkingCount = items.filter((item) => item.state === "checking").length;
  const verifiedCount = items.filter((item) => item.state === "verified").length;
  const noMatchCount = items.filter((item) => item.state === "noMatch").length;
  const ambiguousCount = items.filter((item) => item.state === "ambiguous").length;
  const failedCount = items.filter((item) => item.state === "failed").length;
  const completed = queuedCount + checkingCount === 0;
  mockLibraryCompletionVerificationStatus = {
    batch: {
      ...batch,
      state: completed ? "completed" : "running",
      queuedCount,
      checkingCount,
      verifiedCount,
      discogsVerifiedCount: items.filter(
        (item) => item.state === "verified" && item.provider === "discogs",
      ).length,
      noMatchCount,
      ambiguousCount,
      failedCount,
      completedCount: batch.totalCount - queuedCount - checkingCount,
      estimatedSecondsRemaining: (queuedCount + checkingCount) * 2,
      updatedAt: now,
      completedAt: completed ? now : null,
    },
    recentItems: items,
  };
}

export async function getLibraryCompletionVerificationStatus(): Promise<LibraryCompletionVerificationStatus> {
  if (!isTauriRuntime()) {
    scheduleMockCompletionProgress();
    return mockLibraryCompletionVerificationStatus;
  }
  return commands.getLibraryCompletionVerificationStatus();
}

export async function getLibraryCompletionCoverUrl(candidateId: string, size: ThumbnailSize = 300): Promise<string | null> {
  if (!isTauriRuntime()) {
    return mockLibraryCompletionCovers.get(candidateId)?.dataUrl ?? null;
  }
  return artworkUrl("completion", candidateId, size);
}

export async function enrichLibraryCompletionCover(candidateId: string): Promise<LibraryCompletionCoverEnrichment> {
  if (!isTauriRuntime()) {
    const verification = mockLibraryCompletionVerifications.get(candidateId);
    if (!verification || verification.state !== "verified") {
      throw new Error("Verify this album before looking for cover artwork.");
    }
    const provider = verification.provider === "discogs" ? "discogs" : "musicbrainz";
    const result = {
      candidateId,
      state: "available",
      provider,
      message: provider === "discogs"
        ? "Discogs master artwork is cached locally."
        : "Cover Art Archive artwork is cached locally.",
      hasCover: true,
      checkedAt: new Date().toISOString(),
      dataUrl: mockTimelineCoverUrls[0],
    } satisfies LibraryCompletionCoverEnrichment & { dataUrl: string | null };
    mockLibraryCompletionCovers.set(candidateId, result);
    return result;
  }
  return (commands.enrichLibraryCompletionCover(candidateId)).then((result) => { invalidateArtwork(); return result; });
}

export async function startLibraryCompletionVerification(
  input: StartLibraryCompletionVerificationRequest,
): Promise<LibraryCompletionVerificationStatus> {
  if (!isTauriRuntime()) {
    if (
      mockLibraryCompletionVerificationStatus.batch &&
      mockLibraryCompletionVerificationStatus.batch.state !== "completed"
    ) {
      throw new Error("Finish the current verification batch before starting another one.");
    }
    const selectedIds = new Set(input.candidateIds);
    const candidates = mockLibraryCompletionCandidates.filter((candidate) => {
      if (
        (input.scope === "campaign" && candidate.status !== "candidate") ||
        (input.scope !== "campaign" && candidate.status === "notForMe")
      ) return false;
      if (mockLibraryCompletionVerifications.has(candidate.id)) return false;
      if (input.scope === "campaign") {
        return candidate.evidence.some(
          (evidence) =>
            evidence.source === input.source &&
            Math.floor(evidence.firstYear / 10) * 10 === input.decade,
        );
      }
      return selectedIds.has(candidate.id);
    });
    if (candidates.length === 0) {
      throw new Error("Every album in this scope is already checked or no longer open for verification.");
    }
    const now = new Date().toISOString();
    const recentItems = candidates.map((candidate, index) => ({
      candidateId: candidate.id,
      artist: candidate.artist,
      title: candidate.title,
      state: index === 0 ? "checking" as const : "queued" as const,
      provider: "musicbrainz" as const,
      message: null,
      musicbrainzId: null,
      musicbrainzUrl: null,
      musicbrainzVerificationStatus: null,
      musicbrainzVerificationMessage: null,
      discogsVerificationStatus: null,
      discogsVerificationMessage: null,
      discogsMasterId: null,
      discogsUrl: null,
      updatedAt: now,
    }));
    const label = input.label ?? (
      input.scope === "campaign"
        ? `${input.source === "billboard" ? "Billboard 200" : input.source === "officialUk" ? "Official UK Albums" : "VG Lista"} · ${input.decade}s`
        : input.scope === "candidate"
          ? `${candidates[0].artist} — ${candidates[0].title}`
          : `Selected albums (${candidates.length})`
    );
    mockLibraryCompletionVerificationStatus = {
      batch: {
        id: mockLibraryCompletionVerificationSequence++,
        label,
        source: input.source,
        decade: input.decade,
        state: "running",
        totalCount: candidates.length,
        queuedCount: Math.max(0, candidates.length - 1),
        checkingCount: 1,
        verifiedCount: 0,
        discogsVerifiedCount: 0,
        noMatchCount: 0,
        ambiguousCount: 0,
        failedCount: 0,
        cachedCount: 0,
        completedCount: 0,
        estimatedSecondsRemaining: candidates.length * 2,
        createdAt: now,
        updatedAt: now,
        completedAt: null,
      },
      recentItems,
    };
    scheduleMockCompletionProgress();
    return mockLibraryCompletionVerificationStatus;
  }
  return commands.startLibraryCompletionVerification(input);
}

export async function setLibraryCompletionVerificationState(
  input: SetLibraryCompletionVerificationStateRequest,
): Promise<LibraryCompletionVerificationStatus> {
  if (!isTauriRuntime()) {
    const batch = mockLibraryCompletionVerificationStatus.batch;
    if (!batch || batch.id !== input.batchId || batch.state === "completed") {
      throw new Error("The selected verification batch is already complete or no longer exists.");
    }
    mockLibraryCompletionVerificationStatus = {
      ...mockLibraryCompletionVerificationStatus,
      batch: { ...batch, state: input.state, updatedAt: new Date().toISOString() },
    };
    scheduleMockCompletionProgress();
    return mockLibraryCompletionVerificationStatus;
  }
  return commands.setLibraryCompletionVerificationState(input);
}

export async function retryLibraryCompletionVerificationFailures(batchId: number): Promise<LibraryCompletionVerificationStatus> {
  if (!isTauriRuntime()) {
    const batch = mockLibraryCompletionVerificationStatus.batch;
    if (!batch || batch.id !== batchId || batch.failedCount === 0) {
      throw new Error("This verification batch has no failed checks to retry.");
    }
    const now = new Date().toISOString();
    const recentItems = mockLibraryCompletionVerificationStatus.recentItems.map((item) =>
      item.state === "failed"
        ? {
            ...item,
            state: "queued" as const,
            provider: "musicbrainz" as const,
            message: null,
            musicbrainzVerificationStatus: null,
            musicbrainzVerificationMessage: null,
            discogsVerificationStatus: null,
            discogsVerificationMessage: null,
            discogsMasterId: null,
            discogsUrl: null,
            updatedAt: now,
          }
        : item,
    );
    mockLibraryCompletionVerificationStatus = {
      batch: {
        ...batch,
        state: "running",
        queuedCount: batch.queuedCount + batch.failedCount,
        failedCount: 0,
        completedCount: batch.completedCount - batch.failedCount,
        completedAt: null,
        updatedAt: now,
      },
      recentItems,
    };
    scheduleMockCompletionProgress();
    return mockLibraryCompletionVerificationStatus;
  }
  return commands.retryLibraryCompletionVerificationFailures(batchId);
}

export async function setLibraryCompletionDecision(
  input: SetLibraryCompletionDecisionRequest,
): Promise<LibraryCompletionDecision> {
  if (!isTauriRuntime()) {
    if (input.status === "candidate") {
      mockLibraryCompletionDecisions.delete(input.candidateId);
      return {
        candidateId: input.candidateId,
        status: input.status,
        wishListItemId: null,
        musicbrainzId: input.musicbrainzId ?? null,
        musicbrainzUrl: input.musicbrainzUrl ?? null,
        updatedAt: new Date().toISOString(),
      } satisfies LibraryCompletionDecision;
    }

    let wishListItemId = input.wishListItemId ?? null;
    if (input.status === "wanted" && wishListItemId == null) {
      const item = await addWishListItem({
        entity: "album",
        title: input.title,
        artist: input.artist,
        year: input.chartYear,
        musicbrainzId: input.musicbrainzId ?? null,
        musicbrainzUrl: input.musicbrainzUrl ?? null,
        source: `Library Completion · ${input.source}`,
      });
      wishListItemId = item.id;
    }

    const decision = {
      candidateId: input.candidateId,
      status: input.status,
      wishListItemId,
      musicbrainzId: input.musicbrainzId ?? null,
      musicbrainzUrl: input.musicbrainzUrl ?? null,
      updatedAt: new Date().toISOString(),
    } satisfies LibraryCompletionDecision;
    mockLibraryCompletionDecisions.set(input.candidateId, decision);
    if (input.musicbrainzId) {
      mockLibraryCompletionVerifications.set(input.candidateId, {
        candidateId: input.candidateId,
        artist: input.artist,
        title: input.title,
        state: "verified",
        provider: "musicbrainz",
        message: "MusicBrainz confirmed an official studio-album release group.",
        musicbrainzId: input.musicbrainzId,
        musicbrainzUrl: input.musicbrainzUrl ?? null,
        musicbrainzVerificationStatus: "verified",
        musicbrainzVerificationMessage:
          "MusicBrainz confirmed an official studio-album release group.",
        discogsVerificationStatus: null,
        discogsVerificationMessage: null,
        discogsMasterId: null,
        discogsUrl: null,
        updatedAt: decision.updatedAt,
      });
    }
    return decision;
  }
  return commands.setLibraryCompletionDecision(input);
}

export async function getLibraryCompletionArtists(
  input: LibraryCompletionArtistRequest | null = null,
): Promise<LibraryCompletionArtistResponse> {
  if (!isTauriRuntime()) {
    const decidedCandidates = mockLibraryCompletionArtistCandidates.map((candidate) => {
      const verification = mockLibraryCompletionArtistVerifications.get(candidate.id);
      const decision = mockLibraryCompletionArtistDecisions.get(candidate.id);
      return {
        ...(verification ?? candidate),
        status: decision?.status ?? verification?.status ?? candidate.status,
        wishListItemId:
          decision?.wishListItemId ?? verification?.wishListItemId ?? candidate.wishListItemId,
      };
    });
    const candidates = decidedCandidates.filter((candidate) =>
      !input || candidate.evidence.some((evidence) =>
        (!input.source || evidence.source === input.source) &&
        (!input.chartKind || evidence.chartKind === input.chartKind) &&
        (input.yearFrom == null || evidence.lastYear >= input.yearFrom) &&
        (input.yearTo == null || evidence.firstYear <= input.yearTo),
      ),
    );
    return {
      generatedAt: new Date().toISOString(),
      totalChartArtists: 3_862,
      ownedArtistCount: 2_174,
      totalCandidates: 1_688,
      returnedCandidates: candidates.length,
      truncated: true,
      candidates,
    } satisfies LibraryCompletionArtistResponse;
  }
  return commands.getLibraryCompletionArtists(input);
}

function verifiedMockArtist(candidate: LibraryCompletionArtistCandidate) {
  const now = new Date().toISOString();
  const officialAlbumCount = candidate.id === "talk talk" ? 5 : candidate.id === "grace jones" ? 10 : 4;
  return {
    ...candidate,
    verificationStatus: "verified" as const,
    verificationMessage: `MusicBrainz confirmed ${officialAlbumCount} official studio albums; Discogs independently corroborated the artist.`,
    verificationCheckedAt: now,
    musicbrainzVerificationStatus: "verified" as const,
    musicbrainzVerificationMessage: `MusicBrainz confirmed ${officialAlbumCount} official studio albums for this artist.`,
    musicbrainzId: "11111111-1111-4111-8111-111111111111",
    musicbrainzUrl: "https://musicbrainz.org/artist/11111111-1111-4111-8111-111111111111",
    officialAlbumCount,
    discogsVerificationStatus: "verified" as const,
    discogsVerificationMessage: "Discogs corroborated this artist with an accepted studio-album master.",
    discogsMasterId: "424242",
    discogsUrl: "https://www.discogs.com/master/424242",
    discogsStudioAlbumTitle: candidate.id === "talk talk" ? "The Colour of Spring" : "Preview Studio Album",
  } satisfies LibraryCompletionArtistCandidate;
}

function advanceMockLibraryCompletionArtistVerification() {
  const batch = mockLibraryCompletionArtistVerificationStatus.batch;
  if (!batch || batch.state !== "running") return;
  const now = new Date().toISOString();
  let items = mockLibraryCompletionArtistVerificationStatus.recentItems.map((item) => {
    if (item.state !== "checking") return item;
    const candidate = mockLibraryCompletionArtistCandidates.find(
      (value) => value.id === item.artistId,
    );
    if (candidate) mockLibraryCompletionArtistVerifications.set(item.artistId, verifiedMockArtist(candidate));
    return {
      ...item,
      state: "verified" as const,
      provider: "discogs" as const,
      message: "MusicBrainz confirmed official studio albums; Discogs corroborated the artist.",
      officialAlbumCount: candidate?.id === "talk talk" ? 5 : 4,
      updatedAt: now,
    };
  });
  const nextIndex = items.findIndex((item) => item.state === "queued");
  if (nextIndex >= 0) {
    items = items.map((item, index) =>
      index === nextIndex
        ? { ...item, state: "checking" as const, provider: "musicbrainz" as const, updatedAt: now }
        : item,
    );
  }
  const queuedCount = items.filter((item) => item.state === "queued").length;
  const checkingCount = items.filter((item) => item.state === "checking").length;
  const completed = queuedCount + checkingCount === 0;
  mockLibraryCompletionArtistVerificationStatus = {
    batch: {
      ...batch,
      state: completed ? "completed" : "running",
      queuedCount,
      checkingCount,
      verifiedCount: items.filter((item) => item.state === "verified").length,
      noMatchCount: items.filter((item) => item.state === "noMatch").length,
      ambiguousCount: items.filter((item) => item.state === "ambiguous").length,
      failedCount: items.filter((item) => item.state === "failed").length,
      completedCount: batch.totalCount - queuedCount - checkingCount,
      estimatedSecondsRemaining: (queuedCount + checkingCount) * 2,
      updatedAt: now,
      completedAt: completed ? now : null,
    },
    recentItems: items,
  };
}

export async function getLibraryCompletionArtistVerificationStatus(): Promise<LibraryCompletionArtistVerificationStatus> {
  if (!isTauriRuntime()) {
    scheduleMockCompletionProgress();
    return mockLibraryCompletionArtistVerificationStatus;
  }
  return commands.getLibraryCompletionArtistVerificationStatus();
}

export async function startLibraryCompletionArtistVerification(
  input: StartLibraryCompletionArtistVerificationRequest,
): Promise<LibraryCompletionArtistVerificationStatus> {
  if (!isTauriRuntime()) {
    const current = mockLibraryCompletionArtistVerificationStatus.batch;
    if (current && current.state !== "completed") {
      throw new Error("Finish or pause the current artist verification run before starting another one.");
    }
    const selected = new Set(input.artistIds);
    const candidates = mockLibraryCompletionArtistCandidates.filter(
      (candidate) =>
        selected.has(candidate.id) &&
        candidate.status === "candidate" &&
        (candidate.verificationStatus === "unverified" || candidate.verificationStatus === "failed"),
    );
    if (candidates.length === 0) {
      throw new Error("Every selected artist is already checked or no longer open for verification.");
    }
    const now = new Date().toISOString();
    const recentItems = candidates.map((candidate, index) => ({
      artistId: candidate.id,
      artist: candidate.artist,
      state: index === 0 ? "checking" as const : "queued" as const,
      provider: "musicbrainz" as const,
      message: null,
      officialAlbumCount: 0,
      updatedAt: now,
    }));
    mockLibraryCompletionArtistVerificationStatus = {
      batch: {
        id: mockLibraryCompletionArtistVerificationSequence++,
        label: input.label ?? (candidates.length === 1 ? candidates[0].artist : `${candidates.length} chart artists`),
        state: "running",
        totalCount: candidates.length,
        queuedCount: Math.max(0, candidates.length - 1),
        checkingCount: 1,
        verifiedCount: 0,
        noMatchCount: 0,
        ambiguousCount: 0,
        failedCount: 0,
        completedCount: 0,
        estimatedSecondsRemaining: candidates.length * 2,
        createdAt: now,
        updatedAt: now,
        completedAt: null,
      },
      recentItems,
    };
    scheduleMockCompletionProgress();
    return mockLibraryCompletionArtistVerificationStatus;
  }
  return commands.startLibraryCompletionArtistVerification(input);
}

export async function setLibraryCompletionArtistVerificationState(
  input: SetLibraryCompletionArtistVerificationStateRequest,
): Promise<LibraryCompletionArtistVerificationStatus> {
  if (!isTauriRuntime()) {
    const batch = mockLibraryCompletionArtistVerificationStatus.batch;
    if (!batch || batch.id !== input.batchId || batch.state === "completed") {
      throw new Error("The selected artist verification run is already complete or no longer exists.");
    }
    mockLibraryCompletionArtistVerificationStatus = {
      ...mockLibraryCompletionArtistVerificationStatus,
      batch: { ...batch, state: input.state, updatedAt: new Date().toISOString() },
    };
    scheduleMockCompletionProgress();
    return mockLibraryCompletionArtistVerificationStatus;
  }
  return commands.setLibraryCompletionArtistVerificationState(input);
}

export async function retryLibraryCompletionArtistVerificationFailures(batchId: number): Promise<LibraryCompletionArtistVerificationStatus> {
  if (!isTauriRuntime()) {
    const batch = mockLibraryCompletionArtistVerificationStatus.batch;
    if (!batch || batch.failedCount === 0) {
      throw new Error("This artist verification run has no failed checks to retry.");
    }
    scheduleMockCompletionProgress();
    return mockLibraryCompletionArtistVerificationStatus;
  }
  return commands.retryLibraryCompletionArtistVerificationFailures(batchId);
}

export async function confirmLibraryCompletionArtistMatch(
  input: ConfirmLibraryCompletionArtistMatchRequest,
): Promise<LibraryCompletionArtistCandidate> {
  if (!isTauriRuntime()) {
    const candidate = mockLibraryCompletionArtistCandidates.find(
      (value) => value.id === input.artistId,
    );
    if (!candidate) throw new Error("The selected chart artist is no longer missing from the library.");
    const verified = {
      ...verifiedMockArtist(candidate),
      musicbrainzId: input.candidate.musicbrainzId,
      musicbrainzUrl: input.candidate.musicbrainzUrl,
    };
    mockLibraryCompletionArtistVerifications.set(candidate.id, verified);
    return verified;
  }
  return commands.confirmLibraryCompletionArtistMatch(input);
}

export async function setLibraryCompletionArtistDecision(
  input: SetLibraryCompletionArtistDecisionRequest,
): Promise<LibraryCompletionArtistDecision> {
  if (!isTauriRuntime()) {
    if (input.status === "candidate") {
      mockLibraryCompletionArtistDecisions.delete(input.artistId);
      return {
        artistId: input.artistId,
        status: input.status,
        wishListItemId: null,
        missingAlbumCount: null,
        message: "Returned this artist to the discovery queue.",
        updatedAt: new Date().toISOString(),
      } satisfies LibraryCompletionArtistDecision;
    }
    const verification = mockLibraryCompletionArtistVerifications.get(input.artistId);
    let wishListItemId: number | null = null;
    let missingAlbumCount: number | null = null;
    let message = input.status === "needsReview"
      ? "Saved this chart artist for manual review."
      : "Excluded this chart artist from the active discovery queue.";
    if (input.status === "wanted") {
      if (!verification || verification.verificationStatus !== "verified") {
        throw new Error("Only artists with confirmed official studio albums can be added to the Wish List.");
      }
      const existing = mockWishListItems.find(
        (item) => item.entity === "artist" && item.title.toLocaleLowerCase() === input.artist.toLocaleLowerCase(),
      );
      const count = verification.officialAlbumCount;
      const item = existing ?? {
        id: mockWishListItems.reduce((largest, entry) => Math.max(largest, entry.id), 0) + 1,
        entity: "artist" as const,
        title: input.artist,
        artist: "",
        year: null,
        musicbrainzId: verification.musicbrainzId,
        musicbrainzUrl: verification.musicbrainzUrl,
        source: "Library Completion · Chart artist discovery",
        createdAt: new Date().toISOString(),
        downloadedDeezerAlbumId: null,
        downloadedPath: null,
        downloadedAt: null,
        artistAlbumSummary: {
          officialAlbumCount: count,
          ownedAlbumCount: 0,
          missingAlbumCount: count,
          missingAlbums: Array.from({ length: count }, (_, index) => ({
            releaseGroupId: `33333333-3333-4333-8333-${String(index + 1).padStart(12, "0")}`,
            title: `Official studio album ${index + 1}`,
            year: 1982 + index * 2,
            musicbrainzUrl: `https://musicbrainz.org/release-group/33333333-3333-4333-8333-${String(index + 1).padStart(12, "0")}`,
          })),
          updatedAt: new Date().toISOString(),
        },
      } satisfies WishListItem;
      if (!existing) mockWishListItems = [item, ...mockWishListItems];
      wishListItemId = item.id;
      missingAlbumCount = count;
      message = existing
        ? `${input.artist} is already being tracked with ${count} albums missing.`
        : `Added ${input.artist} with ${count} albums missing.`;
    }
    const decision = {
      artistId: input.artistId,
      status: input.status,
      wishListItemId,
      missingAlbumCount,
      message,
      updatedAt: new Date().toISOString(),
    } satisfies LibraryCompletionArtistDecision;
    mockLibraryCompletionArtistDecisions.set(input.artistId, decision);
    return decision;
  }
  return commands.setLibraryCompletionArtistDecision(input);
}

export async function searchWishListMusicBrainz(
  input: WishListMusicBrainzSearchRequest,
): Promise<WishListMusicBrainzSearchResponse> {
  if (!isTauriRuntime()) {
    const title = input.query.trim();
    const isArtist = input.entity === "artist";
    const albumQueryMatch = isArtist
      ? null
      : title.match(/^(.+?)\s+by\s+(.+?)(?:\s+\((\d{4})\))?$/i);
    const previewAlbumTitle = albumQueryMatch?.[1]?.trim() || title;
    const previewAlbumArtist = input.artist?.trim() || albumQueryMatch?.[2]?.trim() || "Pet Shop Boys";
    const previewAlbumYear = input.year ?? (albumQueryMatch?.[3]
      ? Number(albumQueryMatch[3])
      : 2002);
    const previewIdentity = `${input.entity}\u001f${title}\u001f${previewAlbumArtist}`;
    let previewHash = 0x811c9dc5;
    const previewHex = Array.from({ length: 32 }, (_, index) => {
      previewHash ^= previewIdentity.charCodeAt(index % previewIdentity.length);
      previewHash = Math.imul(previewHash, 0x01000193);
      return ((previewHash >>> ((index % 4) * 8)) & 0xf).toString(16);
    });
    previewHex[12] = "4";
    previewHex[16] = "8";
    const previewMusicBrainzId = [8, 13, 18, 23].reduce(
      (value, position) => `${value.slice(0, position)}-${value.slice(position)}`,
      previewHex.join(""),
    );
    return {
      entity: input.entity,
      query: title,
      candidates: title
        ? [
            {
              entity: input.entity,
              title: isArtist ? title : previewAlbumTitle,
              artist: isArtist ? "" : previewAlbumArtist,
              year: isArtist ? null : previewAlbumYear,
              musicbrainzId: previewMusicBrainzId,
              musicbrainzUrl: isArtist
                ? `https://musicbrainz.org/artist/${previewMusicBrainzId}`
                : `https://musicbrainz.org/release-group/${previewMusicBrainzId}`,
              disambiguation: isArtist ? "Irish alternative rock band" : null,
              country: isArtist ? "IE" : null,
              score: 100,
            },
          ]
        : [],
      searchedAt: new Date().toISOString(),
    } satisfies WishListMusicBrainzSearchResponse;
  }
  return commands.searchWishListMusicbrainz(input);
}

export async function addWishListMusicBrainzCandidate(
  candidate: WishListMusicBrainzCandidate,
): Promise<AddWishListMusicBrainzCandidateResponse> {
  if (!isTauriRuntime()) {
    if (candidate.entity === "artist") {
      const complete = candidate.title.toLowerCase().includes("complete");
      const summary = {
        officialAlbumCount: complete ? 2 : 4,
        ownedAlbumCount: 2,
        missingAlbumCount: complete ? 0 : 2,
        missingAlbums: complete
          ? []
          : [
              {
                releaseGroupId: "33333333-3333-4333-8333-333333333333",
                title: "Engine Alley",
                year: 1995,
                musicbrainzUrl:
                  "https://musicbrainz.org/release-group/33333333-3333-4333-8333-333333333333",
              },
              {
                releaseGroupId: "44444444-4444-4444-8444-444444444444",
                title: "Showroom",
                year: 2018,
                musicbrainzUrl:
                  "https://musicbrainz.org/release-group/44444444-4444-4444-8444-444444444444",
              },
            ],
        updatedAt: new Date().toISOString(),
      } satisfies WishListArtistAlbumSummary;
      if (complete) {
        return {
          added: false,
          item: null,
          message: `You already have all 2 official albums by ${candidate.title}. The artist was not added.`,
          artistAlbumSummary: summary,
        } satisfies AddWishListMusicBrainzCandidateResponse;
      }
      const item = await addWishListItem({
        entity: "artist",
        title: candidate.title,
        artist: "",
        year: null,
        musicbrainzId: candidate.musicbrainzId,
        musicbrainzUrl: candidate.musicbrainzUrl,
        source: "MusicBrainz search",
      });
      item.artistAlbumSummary = summary;
      return {
        added: true,
        item,
        message: `Added ${candidate.title} with 2 albums missing.`,
        artistAlbumSummary: summary,
      } satisfies AddWishListMusicBrainzCandidateResponse;
    }
    const item = await addWishListItem({
      entity: "album",
      title: candidate.title,
      artist: candidate.artist,
      year: candidate.year,
      musicbrainzId: candidate.musicbrainzId,
      musicbrainzUrl: candidate.musicbrainzUrl,
      source: "MusicBrainz search",
    });
    return {
      added: true,
      item,
      message: `Added ${candidate.title} by ${candidate.artist}.`,
      artistAlbumSummary: null,
    } satisfies AddWishListMusicBrainzCandidateResponse;
  }
  return commands.addWishListMusicbrainzCandidate({ candidate });
}

export async function addWishListItem(input: AddWishListItemRequest): Promise<WishListItem> {
  if (!isTauriRuntime()) {
    const existing = mockWishListItems.find((item) =>
      input.musicbrainzId
        ? item.entity === input.entity && item.musicbrainzId === input.musicbrainzId
        : item.entity === input.entity &&
          item.title.localeCompare(input.title, undefined, { sensitivity: "base" }) === 0 &&
          item.artist.localeCompare(input.artist, undefined, { sensitivity: "base" }) === 0,
    );
    if (existing) return existing;
    const item = {
      ...input,
      id: mockWishListItems.reduce((largest, entry) => Math.max(largest, entry.id), 0) + 1,
      createdAt: new Date().toISOString(),
      downloadedDeezerAlbumId: null,
      downloadedPath: null,
      downloadedAt: null,
      artistAlbumSummary: null,
    } satisfies WishListItem;
    mockWishListItems = [item, ...mockWishListItems];
    return item;
  }
  return commands.addWishListItem(input);
}

export async function removeWishListItem(id: number): Promise<void> {
  if (!isTauriRuntime()) {
    mockWishListItems = mockWishListItems.filter((item) => item.id !== id);
    return;
  }
  await commands.removeWishListItem(id);
}

export async function getDeemixPublicApiStatus(): Promise<DeemixPublicApiStatus> {
  if (!isTauriRuntime()) {
    return { available: true, message: null, checkedAt: new Date().toISOString() };
  }
  return commands.getDeemixPublicApiStatus();
}

export async function searchDeemixAlbums(input: DeemixAlbumSearchRequest): Promise<DeemixAlbumSearchResponse> {
  if (!isTauriRuntime()) {
    return {
      query: `${input.artist} ${input.title}`.trim(),
      total: 1,
      matches: [
        {
          id: "240766",
          title: input.title,
          artist: input.artist,
          year: input.year,
          trackCount: 10,
          recordType: "album",
          explicit: false,
          deezerUrl: "https://tidal.com/browse/album/240766",
          matchScore: 100,
          matchLevel: "exact",
          downloadedAt: mockDeemixDownloads.get("240766")?.downloadedAt ?? null,
          downloadedPath:
            mockDeemixDownloads.get("240766")?.destinationPath ?? null,
        },
      ],
      searchedAt: new Date().toISOString(),
    } satisfies DeemixAlbumSearchResponse;
  }
  return commands.searchDeemixAlbums(input);
}

export async function refreshWishListArtistAlbumSummary(wishListItemId: number): Promise<WishListArtistAlbumSummary> {
  if (!isTauriRuntime()) {
    const item = mockWishListItems.find(
      (entry) => entry.id === wishListItemId && entry.entity === "artist",
    );
    if (!item?.musicbrainzId) {
      throw new Error("This artist has no MusicBrainz ID to verify official albums.");
    }
    if (item.artistAlbumSummary) return item.artistAlbumSummary;
    return {
      officialAlbumCount: 0,
      ownedAlbumCount: 0,
      missingAlbumCount: 0,
      missingAlbums: [],
      updatedAt: new Date().toISOString(),
    } satisfies WishListArtistAlbumSummary;
  }
  return commands.refreshWishListArtistAlbumSummary({ wishListItemId });
}

export async function discoverWishListArtistAlbums(wishListItemId: number): Promise<WishListArtistAlbumDiscoveryResponse> {
  if (!isTauriRuntime()) {
    const item = mockWishListItems.find(
      (entry) => entry.id === wishListItemId && entry.entity === "artist",
    );
    if (!item?.musicbrainzId) {
      throw new Error("This artist has no MusicBrainz ID to verify official albums.");
    }
    const fixtures = [
      { id: "102001", title: "Please", year: 1986, tracks: 11 },
      { id: "102002", title: "Actually", year: 1987, tracks: 10 },
      { id: "102003", title: "Behaviour", year: 1990, tracks: 10 },
      { id: "240766", title: "Release", year: 2002, tracks: 10 },
    ];
    return {
      wishListItemId,
      artist: item.title,
      musicbrainzId: item.musicbrainzId,
      officialAlbumCount: fixtures.length,
      searchedAlbumCount: fixtures.length,
      matchedAlbumCount: fixtures.length,
      deemixUnavailable: null,
      truncated: false,
      albums: fixtures.map((album, index) => {
        const receipt = mockDeemixDownloads.get(album.id);
        return {
          releaseGroupId: `00000000-0000-4000-8000-${String(index + 1).padStart(12, "0")}`,
          title: album.title,
          year: album.year,
          secondaryTypes: [],
          musicbrainzUrl: `https://musicbrainz.org/release-group/00000000-0000-4000-8000-${String(index + 1).padStart(12, "0")}`,
          deemixMatches: [
            {
              id: album.id,
              title: album.title,
              artist: item.title,
              year: album.year,
              trackCount: album.tracks,
              recordType: "album",
              explicit: false,
              deezerUrl: `https://tidal.com/browse/album/${album.id}`,
              matchScore: 100,
              matchLevel: "exact" as const,
              downloadedAt: receipt?.downloadedAt ?? null,
              downloadedPath: receipt?.destinationPath ?? null,
            },
          ],
          deemixError: null,
          downloadedDeezerAlbumId: receipt ? album.id : null,
          downloadedPath: receipt?.destinationPath ?? null,
          downloadedAt: receipt?.downloadedAt ?? null,
          inLibrary: index === 1 || index === 3,
        };
      }),
      albumSummary:
        item.artistAlbumSummary ??
        ({
          officialAlbumCount: fixtures.length,
          ownedAlbumCount: 0,
          missingAlbumCount: fixtures.length,
          missingAlbums: fixtures.map((album, index) => ({
            releaseGroupId: `00000000-0000-4000-8000-${String(index + 1).padStart(12, "0")}`,
            title: album.title,
            year: album.year,
            musicbrainzUrl: `https://musicbrainz.org/release-group/00000000-0000-4000-8000-${String(index + 1).padStart(12, "0")}`,
          })),
          updatedAt: new Date().toISOString(),
        } satisfies WishListArtistAlbumSummary),
      searchedAt: new Date().toISOString(),
    } satisfies WishListArtistAlbumDiscoveryResponse;
  }
  return commands.discoverWishListArtistAlbums({ wishListItemId });
}

export async function preflightDeemixAlbumDownload(
  input: DeemixAlbumDownloadPreflightRequest,
): Promise<DeemixAlbumDownloadPreflight> {
  if (!isTauriRuntime()) {
    const receipt = mockDeemixDownloads.get(input.albumId);
    return {
      alreadyDownloaded: Boolean(receipt),
      destinationPath: receipt?.destinationPath ?? null,
      downloadedAt: receipt?.downloadedAt ?? null,
      message: receipt
        ? `This album is already in the configured download folder: ${receipt.destinationPath}`
        : "This album is not currently in the configured download folder.",
    } satisfies DeemixAlbumDownloadPreflight;
  }
  return commands.preflightDeemixAlbumDownload(input);
}

function emitMockDeemixDownloadProgress(
  progress: DeemixAlbumDownloadProgress,
) {
  for (const handler of mockDeemixDownloadProgressHandlers) {
    handler(progress);
  }
}

export async function downloadDeemixAlbum(input: DeemixAlbumDownloadRequest): Promise<DeemixAlbumDownloadSummary> {
  if (!isTauriRuntime()) {
    const steps: DeemixAlbumDownloadProgress[] = [
      {
        requestId: input.requestId,
        albumId: input.albumId,
        phase: "metadata",
        message: "Validating Tidal and loading album metadata…",
        currentTrack: null,
        completedTracks: 0,
        totalTracks: 10,
      },
      {
        requestId: input.requestId,
        albumId: input.albumId,
        phase: "downloading",
        message: "Downloading track 6 of 10…",
        currentTrack: "Unsung",
        completedTracks: 5,
        totalTracks: 10,
      },
      {
        requestId: input.requestId,
        albumId: input.albumId,
        phase: "tagging",
        message: "Tagging track 10 of 10…",
        currentTrack: "Role Model",
        completedTracks: 9,
        totalTracks: 10,
      },
    ];
    for (const progress of steps) {
      emitMockDeemixDownloadProgress(progress);
      await new Promise((resolve) => window.setTimeout(resolve, 120));
    }
    const destinationName = `${input.expectedArtist} - ${input.expectedAlbum}${input.expectedYear ? ` (${input.expectedYear})` : ""}${input.allowDuplicate ? " [2]" : ""}`;
    const completedAt = new Date().toISOString();
    const summary = {
      requestId: input.requestId,
      albumId: input.albumId,
      artist: input.expectedArtist,
      album: input.expectedAlbum,
      year: input.expectedYear,
      quality: "mp3_320",
      destinationPath: `D:\\Music\\Incoming\\${destinationName}`,
      coverPath:
        `D:\\Music\\Incoming\\${destinationName}\\cover.jpg`,
      warning: null,
      trackCount: 10,
      completedAt,
    } satisfies DeemixAlbumDownloadSummary;
    mockDeemixDownloads.set(input.albumId, {
      destinationPath: summary.destinationPath,
      downloadedAt: completedAt,
    });
    if (input.wishListItemId != null) {
      mockWishListItems = mockWishListItems.map((item) =>
        item.id === input.wishListItemId && item.entity === "album"
          ? {
              ...item,
              downloadedDeezerAlbumId: input.albumId,
              downloadedPath: summary.destinationPath,
              downloadedAt: completedAt,
            }
          : item,
      );
    }
    emitMockDeemixDownloadProgress({
      requestId: input.requestId,
      albumId: input.albumId,
      phase: "complete",
      message: "Downloaded and tagged 10 tracks as MP3 320 kbps.",
      currentTrack: null,
      completedTracks: 10,
      totalTracks: 10,
    });
    return summary;
  }
  return commands.downloadDeemixAlbum(input);
}

export async function exportPlaylist(input: ExportPlaylistRequest): Promise<ExportResult> {
  if (!isTauriRuntime()) {
    return finalizeExport({
      path: `Preview runtime / ${input.name.trim() || "playlist"}.m3u8`,
      format: "m3u8",
      rowCount: input.playlist.tracks.filter(
        (track) => track.filePath && track.filename,
      ).length,
    } satisfies RawExportResult);
  }
  return finalizeExport(
    await commands.exportPlaylist(input),
  );
}

export async function getMusicBrainzCacheStatus(cachePath?: string): Promise<MusicBrainzCacheStatus> {
  if (!isTauriRuntime()) {
    const nextCachePath = normalizeMusicBrainzCachePath(
      cachePath ?? mockSettings.musicBrainzCachePath,
    );
    return {
      ...mockMusicBrainzCacheStatus,
      cachePath: nextCachePath,
      resolvedPath: `Preview runtime / ${nextCachePath}`,
    } satisfies MusicBrainzCacheStatus;
  }

  return commands.getMusicbrainzCacheStatus(cachePath ?? null);
}

function mockOriginPreview(
  request: MusicBrainzOriginCountryImportRequest = {},
): MusicBrainzOriginCountryPreview {
  const selectedKeys = new Set(
    (request.artistKeys ?? []).map(normalizeArtistKey).filter(Boolean),
  );
  const rows = mockMusicBrainzOriginPreviewRows
    .filter(
      (row) => selectedKeys.size === 0 || selectedKeys.has(row.localArtistKey),
    )
    .slice(0, request.limit ?? undefined)
    .map((row) => {
      if (
        request.refetch &&
        (row.status === "alreadyImported" || row.status === "manual")
      ) {
        return { ...row, status: "eligible" };
      }
      return row;
    });
  return {
    totalAlbumArtists: mockMusicBrainzOriginCountryStatus.totalAlbumArtists,
    eligibleCount: rows.filter((row) => row.status === "eligible").length,
    alreadyImportedCount: rows.filter(
      (row) => row.status === "alreadyImported" || row.status === "manual",
    ).length,
    skippedCount: rows.filter((row) => row.status === "skipped").length,
    unresolvedCount: rows.filter((row) => row.status === "unresolved").length,
    estimatedSeconds:
      rows.filter((row) => row.status === "eligible").length * 2,
    rows,
  };
}

export async function getMusicBrainzOriginCountryStatus(): Promise<MusicBrainzOriginCountryStatus> {
  if (!isTauriRuntime()) {
    return mockMusicBrainzOriginCountryStatus;
  }

  return commands.getMusicbrainzOriginCountryStatus();
}

export async function previewMusicBrainzOriginCountryImport(
  request: MusicBrainzOriginCountryImportRequest = {},
): Promise<MusicBrainzOriginCountryPreview> {
  if (!isTauriRuntime()) {
    return mockOriginPreview(request);
  }

  return commands.previewMusicbrainzOriginCountryImport(request);
}

export async function importMusicBrainzOriginCountries(
  request: MusicBrainzOriginCountryImportRequest = {},
): Promise<MusicBrainzOriginCountryImportSummary> {
  if (!isTauriRuntime()) {
    const preview = mockOriginPreview(request);
    const eligibleRows = preview.rows.filter(
      (row) => row.status === "eligible",
    );
    const fetchedCount = eligibleRows.length;
    const skippedCount = Math.max(0, preview.rows.length - eligibleRows.length);
    let storedCount = 0;
    let unresolvedCount = 0;
    emitMockMusicBrainzOriginProgress(
      mockOriginProgress(
        "running",
        preview.totalAlbumArtists,
        fetchedCount,
        0,
        0,
        0,
        skippedCount,
        0,
        0,
        null,
        `Ready to fetch ${fetchedCount} eligible artists; ${skippedCount} skipped by preview rules.`,
      ),
    );

    for (const [index, row] of eligibleRows.entries()) {
      emitMockMusicBrainzOriginProgress(
        mockOriginProgress(
          "fetching",
          preview.totalAlbumArtists,
          fetchedCount,
          index,
          index,
          storedCount,
          skippedCount,
          unresolvedCount,
          0,
          row,
          `Fetching ${row.displayArtist} from MusicBrainz.`,
        ),
      );
      await new Promise((resolve) => window.setTimeout(resolve, 180));
      const isUnresolved = row.displayArtist === "Dio" && request.refetch;
      if (isUnresolved) {
        unresolvedCount += 1;
      } else {
        storedCount += 1;
      }
      emitMockMusicBrainzOriginProgress(
        mockOriginProgress(
          isUnresolved ? "unresolved" : "stored",
          preview.totalAlbumArtists,
          fetchedCount,
          index + 1,
          index + 1,
          storedCount,
          skippedCount,
          unresolvedCount,
          0,
          row,
          isUnresolved
            ? `${row.displayArtist} did not return a usable country; saved as unresolved.`
            : `Stored ${row.existingCountryName ?? "origin country"} for ${row.displayArtist}.`,
        ),
      );
    }

    emitMockMusicBrainzOriginProgress(
      mockOriginProgress(
        "completed",
        preview.totalAlbumArtists,
        fetchedCount,
        fetchedCount,
        fetchedCount,
        storedCount,
        skippedCount,
        unresolvedCount,
        0,
        null,
        `Import completed: ${storedCount} succeeded, ${unresolvedCount} unresolved, 0 failed, ${skippedCount} skipped.`,
      ),
    );

    return {
      run: {
        ...mockMusicBrainzOriginRun,
        id: mockMusicBrainzOriginRun.id + 1,
        eligibleCount: fetchedCount,
        fetchedCount,
        skippedCount,
        unresolvedCount,
        startedAt: new Date().toISOString(),
        completedAt: new Date().toISOString(),
      },
      totalAlbumArtists: preview.totalAlbumArtists,
      eligibleCount: fetchedCount,
      fetchedCount,
      storedCount,
      skippedCount,
      unresolvedCount,
      failedCount: 0,
      cancelled: false,
      rows: preview.rows,
    } satisfies MusicBrainzOriginCountryImportSummary;
  }

  return commands.importMusicbrainzOriginCountries(request);
}

export async function cancelMusicBrainzOriginCountryImport(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }

  await commands.cancelMusicbrainzOriginCountryImport();
}

function mockArtistInfoPreview(
  request: MusicBrainzArtistInfoImportRequest = {},
): MusicBrainzArtistInfoPreview {
  const selectedKeys = new Set(
    (request.artistKeys ?? []).map(normalizeArtistKey).filter(Boolean),
  );
  const rows = mockMusicBrainzArtistInfoPreviewRows
    .filter(
      (row) => selectedKeys.size === 0 || selectedKeys.has(row.localArtistKey),
    )
    .slice(0, request.limit ?? undefined)
    .map((row) => {
      if (request.refetch && row.status === "alreadyImported") {
        return { ...row, status: "eligible" };
      }
      return row;
    });
  return {
    totalAlbumArtists: mockMusicBrainzArtistInfoStatus.totalAlbumArtists,
    eligibleCount: rows.filter((row) => row.status === "eligible").length,
    alreadyImportedCount: rows.filter((row) => row.status === "alreadyImported")
      .length,
    skippedCount: rows.filter((row) => row.status === "skipped").length,
    unresolvedCount: rows.filter((row) => row.status === "unresolved").length,
    estimatedSeconds:
      rows.filter((row) => row.status === "eligible").length * 2,
    rows,
  };
}

export async function getMusicBrainzArtistInfoStatus(): Promise<MusicBrainzArtistInfoStatus> {
  if (!isTauriRuntime()) {
    return mockMusicBrainzArtistInfoStatus;
  }

  return commands.getMusicbrainzArtistInfoStatus();
}

export async function previewMusicBrainzArtistInfoImport(
  request: MusicBrainzArtistInfoImportRequest = {},
): Promise<MusicBrainzArtistInfoPreview> {
  if (!isTauriRuntime()) {
    return mockArtistInfoPreview(request);
  }

  return commands.previewMusicbrainzArtistInfoImport(request);
}

export async function importMusicBrainzArtistInfos(
  request: MusicBrainzArtistInfoImportRequest = {},
): Promise<MusicBrainzArtistInfoImportSummary> {
  if (!isTauriRuntime()) {
    const preview = mockArtistInfoPreview(request);
    const eligibleRows = preview.rows.filter(
      (row) => row.status === "eligible",
    );
    const fetchedCount = eligibleRows.length;
    const skippedCount = Math.max(0, preview.rows.length - eligibleRows.length);
    let storedCount = 0;
    let unresolvedCount = 0;
    emitMockMusicBrainzArtistInfoProgress(
      mockArtistInfoProgress(
        "running",
        preview.totalAlbumArtists,
        fetchedCount,
        0,
        0,
        0,
        skippedCount,
        0,
        0,
        null,
        `Ready to fetch ${fetchedCount} eligible artists; ${skippedCount} skipped by preview rules.`,
      ),
    );

    for (const [index, row] of eligibleRows.entries()) {
      emitMockMusicBrainzArtistInfoProgress(
        mockArtistInfoProgress(
          "fetching",
          preview.totalAlbumArtists,
          fetchedCount,
          index,
          index,
          storedCount,
          skippedCount,
          unresolvedCount,
          0,
          row,
          `Fetching artist info for ${row.displayArtist} from MusicBrainz.`,
        ),
      );
      await new Promise((resolve) => window.setTimeout(resolve, 180));
      const isUnresolved =
        row.displayArtist === "Austin Wintory" && request.refetch;
      if (isUnresolved) {
        unresolvedCount += 1;
      } else {
        storedCount += 1;
      }
      emitMockMusicBrainzArtistInfoProgress(
        mockArtistInfoProgress(
          isUnresolved ? "unresolved" : "stored",
          preview.totalAlbumArtists,
          fetchedCount,
          index + 1,
          index + 1,
          storedCount,
          skippedCount,
          unresolvedCount,
          0,
          row,
          isUnresolved
            ? `${row.displayArtist} did not return type, gender, or life-span data; saved as unresolved.`
            : `Stored artist info for ${row.displayArtist}.`,
        ),
      );
    }

    emitMockMusicBrainzArtistInfoProgress(
      mockArtistInfoProgress(
        "completed",
        preview.totalAlbumArtists,
        fetchedCount,
        fetchedCount,
        fetchedCount,
        storedCount,
        skippedCount,
        unresolvedCount,
        0,
        null,
        `Import completed: ${storedCount} succeeded, ${unresolvedCount} unresolved, 0 failed, ${skippedCount} skipped.`,
      ),
    );

    return {
      run: {
        ...mockMusicBrainzArtistInfoRun,
        id: mockMusicBrainzArtistInfoRun.id + 1,
        eligibleCount: fetchedCount,
        fetchedCount,
        skippedCount,
        unresolvedCount,
        startedAt: new Date().toISOString(),
        completedAt: new Date().toISOString(),
      },
      totalAlbumArtists: preview.totalAlbumArtists,
      eligibleCount: fetchedCount,
      fetchedCount,
      storedCount,
      skippedCount,
      unresolvedCount,
      failedCount: 0,
      cancelled: false,
      rows: preview.rows,
    } satisfies MusicBrainzArtistInfoImportSummary;
  }

  return commands.importMusicbrainzArtistInfos(request);
}

export async function cancelMusicBrainzArtistInfoImport(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }

  await commands.cancelMusicbrainzArtistInfoImport();
}

export async function getMusicBrainzArtistDiscography(
  artistKey: string,
  artistName: string,
): Promise<MusicBrainzArtistDiscographyResponse> {
  if (!isTauriRuntime()) {
    const normalizedKey = normalizeArtistKey(artistKey || artistName);
    const mockDiscography = mockMusicBrainzDiscographies[normalizedKey];
    if (mockDiscography) {
      return mockDiscography;
    }
    return {
      artistKey: normalizedKey,
      artistName: artistName || artistKey || "Unknown Artist",
      state: "notFound",
      message: "No MusicBrainz artist match was found in the preview cache.",
      cachePath: mockSettings.musicBrainzCachePath,
      resolvedPath: `Preview runtime / ${mockSettings.musicBrainzCachePath}`,
      musicbrainzMbid: null,
      matchedCacheName: null,
      matchMethod: "none",
      artistLinkState: "none",
      artistLinkIgnored: false,
      suspectMapping: false,
      cachedNameCount: 0,
      totalReleaseGroupCount: 0,
      pureAlbumCount: 0,
      ownedCount: 0,
      missingCount: 0,
      excludedCount: 0,
      localAlbumCount: 0,
      completion: null,
      releaseGroupSource: "cache",
      releaseGroupUpdatedAt: null,
      releases: [],
      candidates: [],
    } satisfies MusicBrainzArtistDiscographyResponse;
  }

  return commands.getMusicbrainzArtistDiscography({ artistKey, artistName });
}

export async function refreshMusicBrainzArtistInfo(input: {
  artistKey: string;
  artistName: string;
  musicbrainzMbid: string | null;
}): Promise<MusicBrainzArtistRefreshResult> {
  if (!isTauriRuntime()) {
    const normalizedKey = normalizeArtistKey(
      input.artistKey || input.artistName,
    );
    const mockDiscography = mockMusicBrainzDiscographies[normalizedKey];
    const fetchedAt = new Date().toISOString();
    if (
      mockDiscography &&
      !mockDiscography.releases.some(
        (row) => row.releaseMbid === "preview-sandbox",
      )
    ) {
      mockDiscography.releases.push({
        releaseMbid: "preview-sandbox",
        title: "Sandbox",
        year: 2026,
        trackCount: null,
        status: "missing",
        localAlbumId: null,
        localAlbumTitle: null,
        localYear: null,
        matchMethod: "none",
        confidence: 0,
        decision: null,
      });
      mockDiscography.releaseGroupSource = "refreshed";
      mockDiscography.releaseGroupUpdatedAt = fetchedAt;
      recomputeMockMusicBrainzDiscographyCounts(mockDiscography);
    }
    const currentOrigin = mockOriginForArtist(
      input.artistName || input.artistKey,
    );
    const origin = applyMockArtistOriginCountry(
      input.artistKey,
      input.artistName,
      input.musicbrainzMbid ?? mockDiscography?.musicbrainzMbid ?? null,
      currentOrigin.originCountryCode ?? "US",
      currentOrigin.originCountryName ?? "United States",
      currentOrigin.originCountryReviewState ?? "imported",
    );
    return {
      artistKey: normalizedKey,
      artistName: input.artistName || input.artistKey || "Unknown Artist",
      musicbrainzMbid:
        input.musicbrainzMbid ??
        mockDiscography?.musicbrainzMbid ??
        "preview-mbid",
      fetchedCount: mockDiscography?.releases.length ?? 0,
      storedCount: mockDiscography?.releases.length ?? 0,
      fetchedAt,
      origin,
    } satisfies MusicBrainzArtistRefreshResult;
  }

  return commands.refreshMusicbrainzArtistReleases(input);
}

export async function setMusicBrainzArtistOriginCountry(input: {
  artistKey: string;
  artistName: string;
  musicbrainzMbid?: string | null;
  countryCode: string;
  countryName?: string | null;
}): Promise<MusicBrainzArtistOriginCountryUpdate> {
  if (!isTauriRuntime()) {
    const countryCode = canonicalCountryCode(input.countryCode);
    if (!/^[A-Z]{2}$/.test(countryCode)) {
      throw new Error("Origin Country must be a two-letter country code.");
    }
    const countryName =
      input.countryName?.trim() || mockCountryNameFromCode(countryCode);
    return applyMockArtistOriginCountry(
      input.artistKey,
      input.artistName,
      input.musicbrainzMbid,
      countryCode,
      countryName,
      "manual",
    );
  }

  return commands.setMusicbrainzArtistOriginCountry(input);
}

export async function setMusicBrainzArtistLink(input: {
  artistKey: string;
  artistName: string;
  action: "verify" | "ignore" | "unlink" | "set";
  musicbrainzMbid?: string | null;
  canonicalName?: string | null;
}): Promise<void> {
  if (!isTauriRuntime()) {
    const normalizedKey = normalizeArtistKey(
      input.artistKey || input.artistName,
    );
    const mockDiscography = mockMusicBrainzDiscographies[normalizedKey];
    if (!mockDiscography) {
      return;
    }

    if (input.action === "unlink") {
      mockDiscography.musicbrainzMbid = null;
      mockDiscography.matchedCacheName = null;
      mockDiscography.artistLinkState = "none";
      mockDiscography.artistLinkIgnored = false;
      mockDiscography.matchMethod = "none";
      mockDiscography.state = "notFound";
      mockDiscography.message =
        "The automatic MusicBrainz match was unlinked. Save a replacement MBID to link this artist again.";
      mockDiscography.releases = [];
      recomputeMockMusicBrainzDiscographyCounts(mockDiscography);
      return;
    }

    const nextMbid =
      input.musicbrainzMbid?.trim() || mockDiscography.musicbrainzMbid;
    const nextName =
      input.canonicalName?.trim() ||
      mockDiscography.matchedCacheName ||
      input.artistName;

    if (input.action === "ignore") {
      mockDiscography.musicbrainzMbid = nextMbid;
      mockDiscography.matchedCacheName = nextName;
      mockDiscography.matchMethod = "ignored";
      mockDiscography.artistLinkState = "ignored";
      mockDiscography.artistLinkIgnored = true;
      mockDiscography.state = "ignored";
      mockDiscography.message = "MusicBrainz is ignored for this local artist.";
      mockDiscography.releases = [];
      mockDiscography.candidates = [];
      recomputeMockMusicBrainzDiscographyCounts(mockDiscography);
      mockDiscography.message = "MusicBrainz is ignored for this local artist.";
      return;
    }

    mockDiscography.musicbrainzMbid = nextMbid;
    mockDiscography.matchedCacheName = nextName;
    mockDiscography.matchMethod =
      input.action === "set" ? "manual-mbid" : "verified-link";
    mockDiscography.artistLinkState = "verified";
    mockDiscography.artistLinkIgnored = false;
    mockDiscography.state = "available";
    mockDiscography.candidates = [];
    recomputeMockMusicBrainzDiscographyCounts(mockDiscography);
    return;
  }

  await commands.setMusicbrainzArtistLink(input);
}

export async function setMusicBrainzReleaseDecision(input: {
  artistKey: string;
  artistName: string;
  musicbrainzMbid: string | null;
  releaseMbid: string;
  decision: "not-in-scope" | "ignored" | "clear" | "include";
  localAlbumId?: string | null;
}): Promise<void> {
  if (!isTauriRuntime()) {
    const normalizedKey = normalizeArtistKey(
      input.artistKey || input.artistName,
    );
    const mockDiscography = mockMusicBrainzDiscographies[normalizedKey];
    if (!mockDiscography) {
      return;
    }

    const nextDecision =
      input.decision === "clear" || input.decision === "include"
        ? null
        : input.decision;
    mockDiscography.releases = mockDiscography.releases.map((row) =>
      row.releaseMbid === input.releaseMbid
        ? applyMockMusicBrainzReleaseDecision(row, nextDecision)
        : row,
    );
    recomputeMockMusicBrainzDiscographyCounts(mockDiscography);
    return;
  }

  await commands.setMusicbrainzReleaseDecision(input);
}

export async function syncMusicBrainzOverlay(
  options: { recordNoop?: boolean } = {},
): Promise<MusicBrainzOverlaySyncResult> {
  if (!isTauriRuntime()) {
    const result = createMockMusicBrainzOverlaySyncResult();
    if (options.recordNoop !== false || result.changedCount > 0) {
      setMockMusicBrainzOverlaySyncLog(
        [result, ...mockMusicBrainzOverlaySyncLog].slice(0, 12),
      );
    }
    return result;
  }

  return commands.syncMusicbrainzOverlay(options.recordNoop ?? true);
}

export async function listMusicBrainzOverlaySyncLog(limit = 12): Promise<MusicBrainzOverlaySyncLogEntry[]> {
  if (!isTauriRuntime()) {
    return mockMusicBrainzOverlaySyncLog.slice(
      0,
      limit,
    ) satisfies MusicBrainzOverlaySyncLogEntry[];
  }

  return commands.listMusicbrainzOverlaySyncLog(limit);
}

function createMockMusicBrainzOverlaySyncResult(): MusicBrainzOverlaySyncLogEntry {
  const syncedAt = new Date().toISOString();
  return {
    id: Date.now(),
    syncPath: mockSettings.musicBrainzOverlaySyncPath,
    syncedAt,
    importedCount: 0,
    exportedCount: 0,
    changedCount: 0,
    summary: "No MusicBrainz overlay changes.",
    artistLinksImported: 0,
    artistLinksExported: 0,
    artistUnlinksImported: 0,
    artistUnlinksExported: 0,
    releaseDecisionsImported: 0,
    releaseDecisionsExported: 0,
    releaseDecisionClearsImported: 0,
    releaseDecisionClearsExported: 0,
    releaseStatusesImported: 0,
    releaseStatusesExported: 0,
    releaseGroupsImported: 0,
    releaseGroupsExported: 0,
  };
}

function applyMockMusicBrainzReleaseDecision(
  row: MusicBrainzArtistReleaseRow,
  decision: "not-in-scope" | "ignored" | null,
): MusicBrainzArtistReleaseRow {
  if (decision) {
    return {
      ...row,
      status: "excluded",
      localAlbumId: null,
      localAlbumTitle: null,
      localYear: null,
      matchMethod: decision,
      confidence: 0,
      decision,
    };
  }

  const owned = Boolean(row.localAlbumTitle);
  return {
    ...row,
    status: owned ? "owned" : "missing",
    matchMethod: owned ? row.matchMethod || "normalized-title" : "none",
    confidence: owned ? row.confidence || 0.92 : 0,
    decision: null,
  };
}

function recomputeMockMusicBrainzDiscographyCounts(
  response: MusicBrainzArtistDiscographyResponse,
) {
  response.ownedCount = response.releases.filter(
    (row) => row.status === "owned",
  ).length;
  response.missingCount = response.releases.filter(
    (row) => row.status === "missing",
  ).length;
  response.excludedCount = response.releases.filter(
    (row) => row.status === "excluded",
  ).length;
  response.pureAlbumCount = response.ownedCount + response.missingCount;
  response.completion =
    response.pureAlbumCount > 0
      ? response.ownedCount / response.pureAlbumCount
      : null;
  response.message = `Matched ${response.pureAlbumCount} scoped MusicBrainz albums against ${response.localAlbumCount} local albums; ${response.excludedCount} excluded by release decisions.`;
}

export async function saveSettings(settings: AppSettings): Promise<AppSettings> {
  const normalizedSettings = normalizeSettings(settings);
  if (!isTauriRuntime()) {
    setMockSettings({
      ...normalizedSettings,
      updatedAt: new Date().toISOString(),
    });
    cacheSettings(mockSettings);
    return mockSettings;
  }

  const saved = normalizeSettings(
    completed(await commands.saveSettings(normalizedSettings)),
  );
  cacheSettings(saved);
  return saved;
}

export async function getImportPreview(sourcePath: string): Promise<ImportPreview | null> {
  if (!isTauriRuntime()) {
    return mockPreparedImport?.sourcePath === sourcePath
      ? mockPreparedImport
      : null;
  }

  return commands.getImportPreview(sourcePath);
}

export async function selectTaggedAlbumFolder(defaultPath?: string): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return selectDirectory(defaultPath, "Choose one complete tagged album folder");
}

export async function prepareImportPreview(sourcePath: string): Promise<ImportPreview> {
  if (!isTauriRuntime()) {
    mockImportCancellationRequested = false;
    emitMockImportProgress({
      status: "preparing",
      sessionId: 42,
      processedRows: 612_000,
      processedBytes: 131_000_000,
      totalBytes: 240_000_000,
      albumCount: 41_820,
      message: "Staging rows and saving a resumable checkpoint.",
    });
    await new Promise((resolve) => window.setTimeout(resolve, 180));
    const wasCancelled = mockImportCancellationRequested;
    mockPreparedImport = {
      sessionId: 42,
      sourcePath,
      sourceSizeBytes: 240_000_000,
      sourceModifiedMs: Date.now(),
      status: wasCancelled ? "cancelled" : "ready",
      processedRows: wasCancelled ? 612_000 : 1_136_420,
      processedBytes: wasCancelled ? 131_000_000 : 240_000_000,
      trackRows: wasCancelled ? 612_000 : 1_136_420,
      albumCount: wasCancelled ? 41_820 : 77_104,
      addedTracks: 6_128,
      changedTracks: 1_442,
      removedTracks: 590,
      addedAlbums: 418,
      changedAlbums: 236,
      removedAlbums: 103,
      suspiciousAlbumCount: 7,
      suspiciousAlbums: [
        {
          albumId: "mock:removed",
          album: "Northern Static",
          albumArtistDisplay: "The Long Signal",
          year: 1998,
          reason: "Rated or loved album would be removed",
          previousTrackCount: 11,
          currentTrackCount: 0,
        },
        {
          albumId: "mock:tracks",
          album: "Low Season",
          albumArtistDisplay: "Glass Harbour",
          year: 2007,
          reason: "Track count falls from 14 to 8",
          previousTrackCount: 14,
          currentTrackCount: 8,
        },
        {
          albumId: "mock:artist",
          album: "Collected Works",
          albumArtistDisplay: null,
          year: 1984,
          reason: "Album artist metadata would disappear",
          previousTrackCount: 18,
          currentTrackCount: 18,
        },
      ],
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
      completedAt: null,
      importRunId: null,
      errorMessage: null,
      canResume: wasCancelled,
      sourceChanged: false,
    };
    emitMockImportProgress({
      status: mockPreparedImport.status,
      sessionId: 42,
      processedRows: mockPreparedImport.processedRows,
      processedBytes: mockPreparedImport.processedBytes,
      totalBytes: mockPreparedImport.sourceSizeBytes,
      albumCount: mockPreparedImport.albumCount,
      message: wasCancelled
        ? "Preparation cancelled. The checkpoint is safe to resume."
        : "Delta ready. Review it before applying the atomic import.",
    });
    return mockPreparedImport;
  }

  return commands.prepareImportPreview(sourcePath);
}

export async function cancelImportPreview(): Promise<void> {
  if (!isTauriRuntime()) {
    mockImportCancellationRequested = true;
    if (mockPreparedImport) {
      mockPreparedImport = {
        ...mockPreparedImport,
        status: "cancelled",
        canResume: true,
        updatedAt: new Date().toISOString(),
      };
    }
    return;
  }

  await commands.cancelImportPreview();
}

export async function applyImportPreview(sessionId: number): Promise<ImportSummary> {
  if (!isTauriRuntime()) {
    if (!mockPreparedImport || mockPreparedImport.sessionId !== sessionId) {
      throw new Error("Prepare the import delta before applying this import.");
    }
    const run: ImportRun = {
      ...mockImportRuns[0],
      id: 42,
      startedAt: new Date().toISOString(),
      completedAt: new Date().toISOString(),
      trackRows: mockPreparedImport.trackRows,
      albumCount: mockPreparedImport.albumCount,
      addedTracks: mockPreparedImport.addedTracks,
      changedTracks: mockPreparedImport.changedTracks,
      removedTracks: mockPreparedImport.removedTracks,
      addedAlbums: mockPreparedImport.addedAlbums,
      changedAlbums: mockPreparedImport.changedAlbums,
      removedAlbums: mockPreparedImport.removedAlbums,
      backupPath: "Preview runtime rollback-42.sqlite3",
    };
    mockPreparedImport = {
      ...mockPreparedImport,
      status: "completed",
      completedAt: run.completedAt,
      importRunId: run.id,
    };
    mockImportRuns.unshift(run);
    emitMockImportProgress({
      status: "completed",
      sessionId,
      processedRows: run.trackRows,
      processedBytes: mockPreparedImport.sourceSizeBytes,
      totalBytes: mockPreparedImport.sourceSizeBytes,
      albumCount: run.albumCount,
      message: "Import applied. The generated backup is ready for rollback.",
    });
    return {
      importRun: run,
      trackRows: run.trackRows,
      albumCount: run.albumCount,
      durationMs: 8_420,
      backupPath: run.backupPath,
    } satisfies ImportSummary;
  }

  return commands.applyImportPreview(sessionId);
}

export async function rollbackImportRun(importRunId: number): Promise<DatabaseRestoreSummary> {
  if (!isTauriRuntime()) {
    const run = mockImportRuns.find((candidate) => candidate.id === importRunId);
    if (!run?.backupPath) {
      throw new Error("This import does not have a rollback backup.");
    }
    return {
      restoredBackup: {
        id: importRunId,
        createdAt: run.startedAt,
        operation: "import",
        sourcePath: run.sourcePath,
        sourceSizeBytes: run.sourceSizeBytes,
        backupPath: run.backupPath,
        fileSizeBytes: 64_000_000,
        trackRows: run.trackRows,
        albumCount: run.albumCount,
        schemaVersion: 25,
        exists: true,
        canRestore: true,
      },
      preRestoreBackupPath: "Preview runtime before-rollback.sqlite3",
      trackCount: run.trackRows,
      albumCount: run.albumCount,
      schemaVersion: 25,
    } satisfies DatabaseRestoreSummary;
  }

  return commands.rollbackImportRun(importRunId);
}

export async function importAlbumCovers(request: CoverImportRequest): Promise<CoverImportSummary> {
  if (!isTauriRuntime()) {
    throw new Error(
      "Start cover import from the Tauri desktop app to access local files and SQLite.",
    );
  }

  return commands.importAlbumCovers(request);
}

export async function importBillboardCharts(sourcePath: string): Promise<BillboardImportSummary> {
  if (!isTauriRuntime()) {
    const matchedAlbums = mockRows.filter(
      (row) => row.trackId === null && row.billboardRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 70,
      chartEntries: 12000,
      matchedAlbums,
      datedAlbums: matchedAlbums,
      durationMs: 0,
    } satisfies BillboardImportSummary;
  }

  return commands.importBillboardCharts(sourcePath);
}

export async function importBillboardSingles(sourcePath: string): Promise<BillboardSinglesImportSummary> {
  if (!isTauriRuntime()) {
    const matchedTracks = mockRows.filter(
      (row) => row.trackId !== null && row.billboardSingleRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 135,
      chartEntries: 18000,
      matchedTracks,
      datedTracks: matchedTracks,
      exactDates: 18_000,
      qualifiedDates: 0,
      missingDates: 0,
      invalidDates: 0,
      durationMs: 0,
    } satisfies BillboardSinglesImportSummary;
  }

  return commands.importBillboardSingles(sourcePath);
}

export async function importVgListaAlbums(sourcePath: string): Promise<VgListaImportSummary> {
  if (!isTauriRuntime()) {
    const matchedItems = mockRows.filter(
      (row) => row.trackId === null && row.vgListaRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 59,
      chartEntries: 52_000,
      matchedItems,
      datedItems: matchedItems,
      durationMs: 0,
    } satisfies VgListaImportSummary;
  }

  return commands.importVgListaAlbums(sourcePath);
}

export async function importVgListaSingles(sourcePath: string): Promise<VgListaImportSummary> {
  if (!isTauriRuntime()) {
    const matchedItems = mockRows.filter(
      (row) => row.trackId !== null && row.vgListaRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 69,
      chartEntries: 76_000,
      matchedItems,
      datedItems: matchedItems,
      durationMs: 0,
    } satisfies VgListaImportSummary;
  }

  return commands.importVgListaSingles(sourcePath);
}

export async function importOfficialUkAlbums(sourcePath: string): Promise<OfficialUkImportSummary> {
  if (!isTauriRuntime()) {
    const matchedItems = mockRows.filter(
      (row) => row.trackId === null && row.officialUkRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 71,
      chartEntries: 278_293,
      matchedItems,
      datedItems: matchedItems,
      durationMs: 0,
    } satisfies OfficialUkImportSummary;
  }

  return commands.importOfficialUkAlbums(sourcePath);
}

export async function importOfficialUkSingles(sourcePath: string): Promise<OfficialUkImportSummary> {
  if (!isTauriRuntime()) {
    const matchedItems = mockRows.filter(
      (row) => row.trackId !== null && row.officialUkRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 75,
      chartEntries: 298_194,
      matchedItems,
      datedItems: matchedItems,
      durationMs: 0,
    } satisfies OfficialUkImportSummary;
  }

  return commands.importOfficialUkSingles(sourcePath);
}

export async function importTiISkuddetSingles(sourcePath: string): Promise<TiISkuddetImportSummary> {
  if (!isTauriRuntime()) {
    const matchedTracks = mockRows.filter(
      (row) => row.trackId !== null && row.tiISkuddetRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 33,
      chartEntries: 17_974,
      matchedTracks,
      datedTracks: matchedTracks,
      skippedRows: 1,
      durationMs: 0,
    } satisfies TiISkuddetImportSummary;
  }

  return commands.importTiISkuddetSingles(sourcePath);
}

export async function importNorsktoppenSingles(sourcePath: string): Promise<NorsktoppenImportSummary> {
  if (!isTauriRuntime()) {
    const matchedTracks = mockRows.filter(
      (row) => row.trackId !== null && row.norsktoppenRank != null,
    ).length;
    return {
      sourcePath,
      filesScanned: 36,
      chartEntries: 22_888,
      matchedTracks,
      datedTracks: matchedTracks,
      skippedRows: 24,
      durationMs: 0,
    } satisfies NorsktoppenImportSummary;
  }

  return commands.importNorsktoppenSingles(sourcePath);
}

export async function getAlbumCoverUrl(albumId: string, size: ThumbnailSize = 300): Promise<string | null> {
  return artworkUrl("album", albumId, size);
}

export function clearCoverImageCache(): void {
  invalidateArtwork();
}

export async function searchLibrary(request: BrowseRequest): Promise<BrowseResponse> {
  if (!isTauriRuntime()) {
    const isTracks = request.view === "tracks";
    const albumIds = new Set(request.filters.albumIds);
    const trackIds = new Set(request.filters.trackIds);
    const artistKeys = new Set(request.filters.artistKeys);
    const genreKeys = new Set(expandGenreFilterKeys(request.filters.genres));
    const excludedGenreKeys = new Set(
      expandGenreFilterKeys(request.filters.excludedGenres),
    );
    const originCountryCodes = new Set(
      (request.filters.originCountryCodes ?? []).map((code) =>
        code.trim().toUpperCase(),
      ),
    );
    const excludedOriginCountryCodes = new Set(
      (request.filters.excludedOriginCountryCodes ?? []).map((code) =>
        code.trim().toUpperCase(),
      ),
    );
    const ratedTracksMin = request.filters.ratedTracksMin;
    const ratedTracksMax = request.filters.ratedTracksMax;
    const yearFrom = request.filters.yearFrom;
    const yearTo = request.filters.yearTo;
    const releaseYearFrom = request.filters.releaseYearFrom;
    const releaseYearTo = request.filters.releaseYearTo;
    const totalMinutesMin = request.filters.totalMinutesMin;
    const totalMinutesMax = request.filters.totalMinutesMax;
    const trackCountMin = request.filters.trackCountMin;
    const trackCountMax = request.filters.trackCountMax;
    const albumRatingMin = request.filters.albumRatingMin;
    const albumRatingMax = request.filters.albumRatingMax;
    const trackRatingMin = request.filters.trackRatingMin;
    const trackRatingMax = request.filters.trackRatingMax;
    const billboardRankMin = request.filters.billboardRankMin;
    const billboardRankMax = request.filters.billboardRankMax;
    const billboardSingleRankMin = request.filters.billboardSingleRankMin;
    const billboardSingleRankMax = request.filters.billboardSingleRankMax;
    const billboardSingleDebutDateFrom =
      request.filters.billboardSingleDebutDateFrom;
    const billboardSingleDebutDateTo =
      request.filters.billboardSingleDebutDateTo;
    const billboardDebutWeekFrom = request.filters.billboardDebutWeekFrom;
    const billboardDebutWeekTo = request.filters.billboardDebutWeekTo;
    const vgListaRankMin = request.filters.vgListaRankMin;
    const vgListaRankMax = request.filters.vgListaRankMax;
    const vgListaDebutWeekFrom = request.filters.vgListaDebutWeekFrom;
    const vgListaDebutWeekTo = request.filters.vgListaDebutWeekTo;
    const officialUkRankMin = request.filters.officialUkRankMin;
    const officialUkRankMax = request.filters.officialUkRankMax;
    const officialUkDebutWeekFrom = request.filters.officialUkDebutWeekFrom;
    const officialUkDebutWeekTo = request.filters.officialUkDebutWeekTo;
    const tiISkuddetRankMin = request.filters.tiISkuddetRankMin;
    const tiISkuddetRankMax = request.filters.tiISkuddetRankMax;
    const tiISkuddetDebutWeekFrom =
      request.filters.tiISkuddetDebutWeekFrom;
    const tiISkuddetDebutWeekTo = request.filters.tiISkuddetDebutWeekTo;
    const norsktoppenRankMin = request.filters.norsktoppenRankMin;
    const norsktoppenRankMax = request.filters.norsktoppenRankMax;
    const norsktoppenDebutWeekFrom = request.filters.norsktoppenDebutWeekFrom;
    const norsktoppenDebutWeekTo = request.filters.norsktoppenDebutWeekTo;
    const lovedTracksMin = request.filters.lovedTracksMin;
    const lovedTracksMax = request.filters.lovedTracksMax;
    const bitrateKbpsMin = request.filters.bitrateKbpsMin;
    const bitrateKbpsMax = request.filters.bitrateKbpsMax;
    const ratingCompletenessMin = normalizePercentFilter(
      request.filters.ratingCompletenessMin,
    );
    const ratingCompletenessMax = normalizePercentFilter(
      request.filters.ratingCompletenessMax,
    );
    const { playCountMin, playCountMax, lastPlayedFrom, lastPlayedTo, notPlayedWithinDays } = request.filters;
    const hasHistory = request.includeListeningHistory
      || ["playCount", "lastPlayed"].includes(request.sort.field)
      || [playCountMin, playCountMax, lastPlayedFrom, lastPlayedTo, notPlayedWithinDays].some(value => value != null);
    const previewTracks = hasHistory ? getPreviewListeningTracks() : [];
    const start = lastPlayedFrom ? new Date(lastPlayedFrom + "T00:00:00").getTime() / 1000 : null;
    const endDate = lastPlayedTo ? new Date(lastPlayedTo + "T00:00:00") : null;
    if (endDate) endDate.setDate(endDate.getDate() + 1);
    const end = endDate ? endDate.getTime() / 1000 : null;
    const cutoff = notPlayedWithinDays == null ? null : Date.now() / 1000 - 86_400 * notPlayedWithinDays;
    const candidates = hasHistory ? mockRows.map(row => {
      const plays = previewTracks.filter(track =>
        row.trackId == null ? track.albumId === row.albumId : track.trackId === row.trackId,
      );
      return {
        ...row,
        playCount: plays.reduce((total, track) => total + track.plays, 0),
        lastPlayedAt: plays.length > 0 ? Math.max(...plays.map(track => track.lastPlayedAt)) : null,
      };
    }) : mockRows;
    const rows = candidates.filter((row) => {
      const lastPlayed = row.lastPlayedAt;
      if (!matchesNumberRange(row.playCount ?? 0, playCountMin, playCountMax)
        || (start != null && (lastPlayed == null || lastPlayed < start))
        || (end != null && (lastPlayed == null || lastPlayed >= end))
        || (cutoff != null && lastPlayed != null && lastPlayed >= cutoff)) return false;
      const matchesView = isTracks
        ? row.trackId !== null
        : row.trackId === null;
      const artistKey = previewArtistId(row.albumId, row.albumArtistDisplay);
      const genreKey = normalizeGenreKey(row.canonicalGenre);
      const ratedTracks = row.ratedTracks ?? 0;
      const ratingCompleteness = row.ratingCompleteness ?? 0;
      const artistInfo = mockArtistInfoForArtist(row.albumArtistDisplay);
      const lovedTracks = isTracks
        ? row.love === "L"
          ? 1
          : 0
        : (row.lovedTracks ?? 0);
      const bitrate = isTracks ? row.bitrateKbps : row.minBitrateKbps;
      return (
        matchesView &&
        (albumIds.size === 0 || albumIds.has(row.albumId)) &&
        (!isTracks || trackIds.size === 0 || (row.trackId != null && trackIds.has(row.trackId))) &&
        (artistKeys.size === 0 || artistKeys.has(artistKey)) &&
        (genreKeys.size === 0 || genreKeys.has(genreKey)) &&
        !excludedGenreKeys.has(genreKey) &&
        (originCountryCodes.size === 0 ||
          originCountryCodes.has(
            (row.originCountryCode ?? "").trim().toUpperCase(),
          )) &&
        !excludedOriginCountryCodes.has(
          (row.originCountryCode ?? "").trim().toUpperCase(),
        ) &&
        (!request.filters.missingOriginCountry || !row.originCountryCode) &&
        matchesArtistInfoFilters(artistInfo, request.filters) &&
        matchesNumberRange(row.year, yearFrom, yearTo) &&
        matchesNumberRange(row.releaseYear, releaseYearFrom, releaseYearTo) &&
        matchesIsoWeekRange(
          row.billboardDebutWeekKey,
          row.billboardDebutYear,
          row.billboardDebutWeek,
          billboardDebutWeekFrom,
          billboardDebutWeekTo,
        ) &&
        matchesMinuteRange(
          isTracks ? row.trackSeconds : row.totalSeconds,
          totalMinutesMin,
          totalMinutesMax,
        ) &&
        matchesNumberRange(row.totalTracks, trackCountMin, trackCountMax) &&
        matchesNumberRange(ratedTracks, ratedTracksMin, ratedTracksMax) &&
        matchesNumberRange(
          row.effectiveAlbumRating,
          albumRatingMin,
          albumRatingMax,
        ) &&
        matchesTrackRatingRange(
          row,
          isTracks,
          trackRatingMin,
          trackRatingMax,
        ) &&
        matchesNumberRange(
          row.billboardRank,
          billboardRankMin,
          billboardRankMax,
        ) &&
        (!isTracks ||
          matchesNumberRange(
            row.billboardSingleRank,
            billboardSingleRankMin,
            billboardSingleRankMax,
          )) &&
        (!isTracks ||
          matchesIsoDateRange(
            row.billboardSingleDebutDate,
            billboardSingleDebutDateFrom,
            billboardSingleDebutDateTo,
          )) &&
        matchesNumberRange(
          row.vgListaRank,
          vgListaRankMin,
          vgListaRankMax,
        ) &&
        matchesIsoWeekRange(
          row.vgListaDebutWeekKey,
          row.vgListaDebutYear,
          row.vgListaDebutWeek,
          vgListaDebutWeekFrom,
          vgListaDebutWeekTo,
        ) &&
        matchesNumberRange(
          row.officialUkRank,
          officialUkRankMin,
          officialUkRankMax,
        ) &&
        matchesIsoWeekRange(
          row.officialUkDebutWeekKey,
          row.officialUkDebutYear,
          row.officialUkDebutWeek,
          officialUkDebutWeekFrom,
          officialUkDebutWeekTo,
        ) &&
        (!isTracks ||
          matchesNumberRange(
            row.tiISkuddetRank,
            tiISkuddetRankMin,
            tiISkuddetRankMax,
          )) &&
        (!isTracks ||
          matchesIsoWeekRange(
            row.tiISkuddetDebutWeekKey,
            row.tiISkuddetDebutYear,
            row.tiISkuddetDebutWeek,
            tiISkuddetDebutWeekFrom,
            tiISkuddetDebutWeekTo,
          )) &&
        (!isTracks ||
          matchesNumberRange(
            row.norsktoppenRank,
            norsktoppenRankMin,
            norsktoppenRankMax,
          )) &&
        (!isTracks ||
          matchesIsoWeekRange(
            row.norsktoppenDebutWeekKey,
            row.norsktoppenDebutYear,
            row.norsktoppenDebutWeek,
            norsktoppenDebutWeekFrom,
            norsktoppenDebutWeekTo,
          )) &&
        (lovedTracksMin == null || lovedTracks >= lovedTracksMin) &&
        (lovedTracksMax == null || lovedTracks <= lovedTracksMax) &&
        matchesNumberRange(bitrate, bitrateKbpsMin, bitrateKbpsMax) &&
        (!request.filters.mixedAudioQuality || row.mixedAudioQuality === true) &&
        (ratingCompletenessMin == null ||
          ratingCompleteness >= ratingCompletenessMin) &&
        (ratingCompletenessMax == null ||
          ratingCompleteness <= ratingCompletenessMax) &&
        (!request.filters.notFullyRated || ratingCompleteness < 1) &&
        matchesMissingFields(row, isTracks, request.filters.missingFields)
      );
    });
    const sorted = [...rows];
    if (request.sort.field === "random") {
      for (let index = sorted.length - 1; index > 0; index -= 1) {
        const swapIndex = Math.floor(Math.random() * (index + 1));
        [sorted[index], sorted[swapIndex]] = [sorted[swapIndex], sorted[index]];
      }
    } else if (request.sort.field === "lastPlayed") {
      sorted.sort((left, right) => {
        const missing = Number(left.lastPlayedAt == null) - Number(right.lastPlayedAt == null);
        const comparison = (left.lastPlayedAt ?? 0) - (right.lastPlayedAt ?? 0);
        return missing || (request.sort.direction === "desc" ? -comparison : comparison);
      });
    } else {
      sorted.sort((left, right) =>
        compareBrowseRows(left, right, request.sort.field),
      );
      if (request.sort.direction === "desc") {
        sorted.reverse();
      }
    }
    return {
      view: request.view,
      rows: sorted.slice(request.offset, request.offset + request.limit),
      total: sorted.length,
      limit: request.limit,
      offset: request.offset,
    } satisfies BrowseResponse;
  }

  return commands.searchLibrary(request);
}

/** Search a whole chart, past its limit, and return each match with its place in the ranking. */
export async function filterChart(
  request: BrowseRequest,
  filters: ChartLiveFilters,
): Promise<{ rows: RankedChartRow[]; total: number }> {
  if (!isTauriRuntime()) {
    const chart = await searchLibrary({ ...request, offset: 0, limit: Number.MAX_SAFE_INTEGER });
    const rows = filterRankedChartRows(chart.rows, filters, request.view);
    return { rows: rows.slice(0, 500), total: rows.length };
  }
  return commands.filterChart(request, filters);
}

export async function autoResolveArtist(artistId: string): Promise<ArtistAutoResolveResult> {
  if (isTauriRuntime()) return commands.autoResolveArtist(artistId);
  const artist = mockArtists.find((row) => row.id === artistId);
  const result: ArtistAutoResolveResult = {
    artistId, artistName: artist?.name ?? artistId, status: "skipped", candidates: [],
    message: "Artist is already linked or no longer available.",
  };
  if (!artist || artist.musicBrainzMbid?.trim()) return result;
  if (artist.id !== "head east") return { ...result, status: "not-found", message: "No match in the browser preview fixtures." };
  const mbid = "1f6fdb90-95a2-419e-9994-b406d562caac";
  await refreshMusicBrainzArtistInfo({ artistKey: artist.id, artistName: artist.name, musicbrainzMbid: mbid });
  Object.assign(artist, {
    musicBrainzMbid: mbid, musicBrainzSortName: "Head East", musicBrainzArtistType: "Group",
    musicBrainzBeginDate: "1969", musicBrainzBeginYear: 1969, musicBrainzEnded: false,
    musicBrainzBeginAreaName: "Illinois, United States", musicBrainzInfoReviewState: "unverified",
    musicBrainzInfoFetchedAt: new Date().toISOString(),
  });
  return { ...result, status: "updated", message: "MBID saved and artist info updated (browser preview).",
    candidates: [{ id: mbid, name: artist.name, country: "US", disambiguation: null }] };
}

export async function listArtists(request: ArtistListRequest): Promise<ArtistListResponse> {
  if (!isTauriRuntime()) {
    for (const year of [request.yearFrom, request.yearTo]) {
      if (year != null && (!Number.isInteger(year) || year < 1 || year > 9999)) throw new Error("Years must be between 1 and 9999");
    }
    if (request.yearFrom != null && request.yearTo != null && request.yearFrom > request.yearTo) throw new Error("Year from must not be later than Year to");
    const searchText = request.searchText.trim().toLowerCase();
    const filtered = mockArtists.filter((artist) =>
      artist.albumCount > 0 && `${artist.name} ${artist.disambiguation ?? ""}`.toLowerCase().includes(searchText) &&
      matchesArtistInfo(artist, request) &&
      ((request.yearFrom == null && request.yearTo == null) || mockRows.some((row) =>
        row.trackId === null && previewArtistId(row.albumId, row.albumArtistDisplay) === artist.id && row.year != null &&
        (request.yearFrom == null || row.year >= request.yearFrom) && (request.yearTo == null || row.year <= request.yearTo))),
    );
    const sorted = [...filtered].sort((left, right) =>
      compareArtists(left, right, request.sort.field),
    );
    if (request.sort.direction === "desc") {
      sorted.reverse();
    }
    return {
      rows: sorted.slice(request.offset, request.offset + request.limit),
      total: sorted.length,
      limit: request.limit,
      offset: request.offset,
    } satisfies ArtistListResponse;
  }

  return commands.listArtists(request);
}

export async function getArtistChart(request: ArtistChartRequest): Promise<ArtistChartResponse> {
  if (!isTauriRuntime()) {
    return { metric: request.metric, rows: [], total: 0, limit: request.limit, offset: request.offset };
  }

  return commands.getArtistChart(request);
}

export async function getArtistTrackHighlights(artistId: string): Promise<ArtistTrackHighlights> {
  if (!isTauriRuntime()) {
    const artist = mockArtists.find((candidate) => candidate.id === artistId);
    const rows = mockRows.filter(
      (row) =>
        row.trackId != null &&
        normalizeArtistKey(row.albumArtistDisplay ?? row.displayArtist ?? "") ===
          artistId,
    );
    const chartTracks = rows.flatMap((row) => {
      const histories: ArtistTrackChartHistory[] = [];
      const addHistory = (
        chart: ArtistTrackChartHistory["chart"],
        peak: number | null,
        entryDate: string | null,
      ) => {
        if (peak == null) return;
        histories.push({
          chart,
          entryDate,
          endDate: chart === "billboard" ? null : entryDate,
          weeksOnChart: chart === "billboard" ? null : 1,
          peak,
        });
      };
      addHistory(
        "billboard",
        row.billboardSingleRank,
        row.billboardSingleDebutDate,
      );
      addHistory("officialUk", row.officialUkRank, row.officialUkDebutWeekKey);
      addHistory("vgLista", row.vgListaRank, row.vgListaDebutWeekKey);
      addHistory(
        "tiISkuddet",
        row.tiISkuddetRank,
        row.tiISkuddetDebutDate,
      );
      addHistory(
        "norsktoppen",
        row.norsktoppenRank,
        row.norsktoppenDebutDate,
      );
      return histories.length === 0
        ? []
        : [
            {
              trackId: row.trackId!,
              title: row.title ?? "Unknown track",
              displayArtist:
                row.displayArtist ?? row.albumArtistDisplay ?? artist?.name ?? artistId,
              album: row.album,
              year: row.releaseYear ?? row.year,
              charts: histories,
            },
          ];
    });

    return {
      artistId,
      artistName: artist?.name ?? artistId,
      lovedTracks: rows
        .filter((row) => row.love?.trim().toUpperCase() === "L")
        .map((row) => ({
          trackId: row.trackId!,
          title: row.title ?? "Unknown track",
          displayArtist:
            row.displayArtist ?? row.albumArtistDisplay ?? artist?.name ?? artistId,
          album: row.album,
          year: row.releaseYear ?? row.year,
          seconds: row.trackSeconds,
          rating: row.normalizedRating,
        })),
      chartTracks,
    } satisfies ArtistTrackHighlights;
  }

  return commands.getArtistTrackHighlights(artistId);
}

export async function listGenres(request: GenreListRequest): Promise<GenreListResponse> {
  if (!isTauriRuntime()) {
    const searchText = request.searchText.trim().toLowerCase();
    const filtered = mockGenres.filter((genre) =>
      genre.name.toLowerCase().includes(searchText),
    );
    const sorted = [...filtered].sort((left, right) =>
      compareGenres(left, right, request.sort.field),
    );
    if (request.sort.direction === "desc") {
      sorted.reverse();
    }
    return {
      rows: sorted.slice(request.offset, request.offset + request.limit),
      total: sorted.length,
      limit: request.limit,
      offset: request.offset,
    } satisfies GenreListResponse;
  }

  return commands.listGenres(request);
}

function normalizedTimelineGenre(value: string) {
  return value.trim().toLocaleLowerCase();
}

function expandedTimelineGenres(values: string[]) {
  const expanded = new Set<string>();
  values.forEach((value) => {
    const normalized = normalizedTimelineGenre(value);
    if (!normalized) return;
    if (normalized === "score" || normalized === "scores") {
      scoreGenreGroup.forEach((genre) => expanded.add(genre));
    } else {
      expanded.add(normalized);
    }
  });
  return expanded;
}

type MockTimelineAlbum = {
  albumId: string;
  album: string | null;
  albumArtistDisplay: string | null;
  canonicalGenre: string;
  year: number;
};

const mockTimelineProfiles = [
  { genre: "Classical", start: 1900, end: 1994, peak: 1934, count: 360 },
  { genre: "Jazz", start: 1910, end: 2014, peak: 1948, count: 320 },
  { genre: "Rock", start: 1950, end: 2026, peak: 1978, count: 480 },
  { genre: "Electronic", start: 1948, end: 2026, peak: 2001, count: 340 },
  { genre: "Hip-Hop", start: 1978, end: 2026, peak: 2000, count: 250 },
  { genre: "Metal", start: 1965, end: 2026, peak: 2005, count: 230 },
  { genre: "Ambient", start: 1960, end: 2026, peak: 1997, count: 210 },
] as const;

function mockTimelineUnit(seed: number) {
  const value = Math.sin(seed * 12.9898 + 78.233) * 43_758.5453;
  return value - Math.floor(value);
}

function mockTimelineAlbums(): MockTimelineAlbum[] {
  return mockTimelineProfiles.flatMap((profile, profileIndex) =>
    Array.from({ length: profile.count }, (_, index) => {
      const unit = mockTimelineUnit(index + profileIndex * 1009 + 1);
      const year =
        index === 0
          ? profile.start
          : index === 1
            ? profile.end
            : index === 2
              ? profile.peak
              : Math.round(
                  unit < 0.5
                    ? profile.start +
                        Math.sqrt(unit * 2) * (profile.peak - profile.start)
                    : profile.end -
                        Math.sqrt((1 - unit) * 2) *
                          (profile.end - profile.peak),
                );
      return {
        albumId: `mock-timeline:${normalizedTimelineGenre(profile.genre)}:${index}`,
        album: `${profile.genre} Archive ${String(index + 1).padStart(3, "0")}`,
        albumArtistDisplay: `${profile.genre} Ensemble ${1 + (index % 23)}`,
        canonicalGenre: profile.genre,
        year,
      };
    }),
  );
}

function mockGenreTimeline(request: GenreTimelineRequest): GenreTimelineResponse {
  const actualAlbumRows = Array.from(
    new Map(
      mockRows
        .filter(
          (row) =>
            row.trackId == null &&
            row.year != null &&
            row.canonicalGenre?.trim(),
        )
        .map((row) => [row.albumId, row]),
    ).values(),
  ).map((row) => ({
    albumId: row.albumId,
    album: row.album,
    albumArtistDisplay: row.albumArtistDisplay,
    canonicalGenre: row.canonicalGenre ?? "Unknown",
    year: row.year ?? 0,
  }));
  const albumRows: MockTimelineAlbum[] = [
    ...mockTimelineAlbums(),
    ...actualAlbumRows,
  ];
  const availableYears = albumRows
    .map((row) => row.year)
    .filter((year): year is number => year != null);
  const included = expandedTimelineGenres(request.genres);
  const excluded = expandedTimelineGenres(request.excludedGenres);
  const rawYearFrom = request.yearFrom ?? Number.NEGATIVE_INFINITY;
  const rawYearTo = request.yearTo ?? Number.POSITIVE_INFINITY;
  const minimumYear = Math.min(rawYearFrom, rawYearTo);
  const maximumYear = Math.max(rawYearFrom, rawYearTo);
  const hasYearFilter = request.yearFrom != null || request.yearTo != null;
  const filtered = albumRows.filter((row) => {
    const genreId = normalizedTimelineGenre(row.canonicalGenre ?? "");
    const year = row.year ?? 0;
    if (hasYearFilter && (year < minimumYear || year > maximumYear)) return false;
    if (included.size > 0 && !included.has(genreId)) return false;
    return !excluded.has(genreId);
  });
  const grouped = new Map<
    string,
    {
      id: string;
      name: string;
      albumCount: number;
      firstYear: number;
      lastYear: number;
      peakYear: number;
      peakAlbumCount: number;
      years: Map<number, number>;
    }
  >();
  filtered.forEach((row) => {
    const id = normalizedTimelineGenre(row.canonicalGenre ?? "Unknown");
    const year = row.year ?? 0;
    const existing = grouped.get(id) ?? {
      id,
      name: row.canonicalGenre ?? "Unknown",
      albumCount: 0,
      firstYear: year,
      lastYear: year,
      peakYear: year,
      peakAlbumCount: 0,
      years: new Map<number, number>(),
    };
    existing.albumCount += 1;
    existing.firstYear = Math.min(existing.firstYear, year);
    existing.lastYear = Math.max(existing.lastYear, year);
    existing.years.set(year, (existing.years.get(year) ?? 0) + 1);
    grouped.set(id, existing);
  });
  const selected = Array.from(grouped.values())
    .sort(
      (left, right) =>
        right.albumCount - left.albumCount || left.name.localeCompare(right.name),
    )
    .slice(0, Math.max(1, request.genreLimit));
  selected.forEach((genre) => {
    genre.years.forEach((albumCount, year) => {
      if (albumCount > genre.peakAlbumCount) {
        genre.peakAlbumCount = albumCount;
        genre.peakYear = year;
      }
    });
  });
  const selectedIds = new Set(selected.map((genre) => genre.id));
  const allAlbumPoints = filtered
    .filter((row) => selectedIds.has(normalizedTimelineGenre(row.canonicalGenre ?? "")))
    .sort(
      (left, right) =>
        left.year - right.year ||
        left.canonicalGenre.localeCompare(right.canonicalGenre) ||
        left.albumId.localeCompare(right.albumId),
    )
    .map((row) => ({
      albumId: row.albumId,
      album: row.album,
      albumArtistDisplay: row.albumArtistDisplay,
      genreId: normalizedTimelineGenre(row.canonicalGenre ?? "Unknown"),
      genre: row.canonicalGenre ?? "Unknown",
      year: row.year ?? 0,
    }));
  const pointLimit = Math.max(0, request.albumPointLimit);
  const albums =
    allAlbumPoints.length <= pointLimit
      ? allAlbumPoints
      : Array.from({ length: pointLimit }, (_, index) =>
          allAlbumPoints[Math.floor((index * allAlbumPoints.length) / pointLimit)],
        );

  return {
    genres: selected.map(({ years: _years, ...genre }) => genre),
    yearCounts: selected.flatMap((genre) =>
      Array.from(genre.years, ([year, albumCount]) => ({
        genreId: genre.id,
        year,
        albumCount,
      })),
    ),
    albums,
    matchingAlbumCount: filtered.length,
    matchingGenreCount: grouped.size,
    datedAlbumCount: albumRows.length,
    availableYearFrom:
      availableYears.length > 0 ? Math.min(...availableYears) : null,
    availableYearTo:
      availableYears.length > 0 ? Math.max(...availableYears) : null,
  };
}

export async function getGenreTimeline(request: GenreTimelineRequest): Promise<GenreTimelineResponse> {
  if (!isTauriRuntime()) {
    return mockGenreTimeline(request);
  }

  return commands.getGenreTimeline(request);
}

const mockArtistCareerProfiles = [
  { id: "kate bush", name: "Kate Bush", genre: "Art Pop", start: 1978, years: [1978, 1980, 1985, 1989, 1993, 2005, 2011] },
  { id: "david bowie", name: "David Bowie", genre: "Rock", start: 1967, years: [1967, 1971, 1972, 1977, 1983, 2002, 2016] },
  { id: "the cure", name: "The Cure", genre: "Post-Punk", start: 1979, years: [1979, 1982, 1985, 1989, 1992, 2004, 2008] },
  { id: "bjork", name: "Björk", genre: "Electronic", start: 1993, years: [1993, 1995, 1997, 2001, 2007, 2015, 2022] },
  { id: "radiohead", name: "Radiohead", genre: "Alternative", start: 1993, years: [1993, 1995, 1997, 2000, 2007, 2011, 2016] },
  { id: "joni mitchell", name: "Joni Mitchell", genre: "Folk", start: 1968, years: [1968, 1971, 1974, 1976, 1982, 1994, 2007] },
  { id: "kendrick lamar", name: "Kendrick Lamar", genre: "Hip-Hop", start: 2011, years: [2011, 2012, 2015, 2016, 2017, 2022, 2024] },
  { id: "kiss", name: "KISS", genre: "Hard Rock", start: 1974, years: [1974, 1975, 1976, 1977, 1978, 1979, 1980, 1981, 1982, 1983, 1984, 1985, 1987, 1989, 1992, 1997, 1998, 2009, 2010, 2012] },
  { id: "ozzy osbourne", name: "Ozzy Osbourne", genre: "Heavy Metal", start: 1980, years: [1980, 1981, 1982, 1983, 1986, 1988, 1991, 1995, 2001, 2005, 2007, 2010, 2014, 2016, 2018, 2020, 2022] },
] as const;

function mockArtistTimeline(request: ArtistTimelineRequest): ArtistTimelineResponse {
  const requestedArtists = new Set(request.artists.map(normalizedTimelineGenre));
  const included = expandedTimelineGenres(request.genres);
  const excluded = expandedTimelineGenres(request.excludedGenres);
  const yearFrom = Math.min(
    request.yearFrom ?? Number.NEGATIVE_INFINITY,
    request.yearTo ?? Number.POSITIVE_INFINITY,
  );
  const yearTo = Math.max(
    request.yearFrom ?? Number.NEGATIVE_INFINITY,
    request.yearTo ?? Number.POSITIVE_INFINITY,
  );
  const profiles = mockArtistCareerProfiles
    .filter((profile) => {
      const genre = normalizedTimelineGenre(profile.genre);
      if (requestedArtists.size > 0 && !requestedArtists.has(profile.id) && !requestedArtists.has(normalizedTimelineGenre(profile.name))) return false;
      if (included.size > 0 && !included.has(genre)) return false;
      return !excluded.has(genre);
    })
    .slice(0, Math.max(1, request.artistLimit));
  const albums: ArtistTimelineAlbum[] = profiles.flatMap((profile, profileIndex) =>
    profile.years
      .filter((year) => year >= yearFrom && year <= yearTo)
      .map((year, albumIndex) => {
        const emphasis = [0.42, 0.7, 0.95, 0.58, 0.82, 0.48, 0.9][albumIndex] ?? 0.5;
        const billboardRank = albumIndex % 3 === 0 ? Math.max(1, Math.round(145 - emphasis * 140)) : null;
        const officialUkRank = albumIndex % 3 !== 1 ? Math.max(1, Math.round(92 - emphasis * 90)) : null;
        const vgListaRank = albumIndex % 2 === 0 ? Math.max(1, Math.round(38 - emphasis * 36)) : null;
        const chartPeak =
          (billboardRank == null ? 0 : 0.42 * (1 - (billboardRank - 1) / 199)) +
          (officialUkRank == null ? 0 : 0.42 * (1 - (officialUkRank - 1) / 99)) +
          (vgListaRank == null ? 0 : 0.16 * (1 - (vgListaRank - 1) / 39));
        return {
          albumId: `mock-career:${profile.id}:${year}`,
          album: `${profile.name} · ${year}`,
          artistId: profile.id,
          artist: profile.name,
          year,
          albumScore: Math.round((70 + emphasis * 165 + profileIndex * 3) * 10) / 10,
          lovedTracks: 1 + ((albumIndex + profileIndex) % 6),
          billboardRank,
          officialUkRank,
          vgListaRank,
          chartPeak,
          coverPath: mockTimelineCoverUrls[(albumIndex + profileIndex) % mockTimelineCoverUrls.length],
        };
      }),
  );
  const artists: ArtistTimelineArtist[] = profiles.flatMap((profile, index) => {
    const artistAlbums = albums.filter((album) => album.artistId === profile.id);
    if (artistAlbums.length === 0) return [];
    return [{
      id: profile.id,
      name: profile.name,
      albumCount: artistAlbums.length,
      firstYear: Math.min(...artistAlbums.map((album) => album.year)),
      lastYear: Math.max(...artistAlbums.map((album) => album.year)),
      averageAlbumScore: artistAlbums.reduce((total, album) => total + (album.albumScore ?? 0), 0) / artistAlbums.length,
      lovedTracks: artistAlbums.reduce((total, album) => total + album.lovedTracks, 0),
      topGenre: profile.genre,
      portraitAvailable: false,
      representativeAlbumId: artistAlbums[0]?.albumId ?? null,
      representativeAlbum: artistAlbums[0]?.album ?? null,
      representativeCoverPath: mockTimelineCoverUrls[index % mockTimelineCoverUrls.length],
    }];
  });
  const allYears = mockArtistCareerProfiles.flatMap((profile) => [...profile.years]);
  return {
    artists,
    albums,
    matchingAlbumCount: albums.length,
    matchingArtistCount: artists.length,
    datedAlbumCount: allYears.length,
    availableYearFrom: Math.min(...allYears),
    availableYearTo: Math.max(...allYears),
  };
}

export async function getArtistTimeline(request: ArtistTimelineRequest): Promise<ArtistTimelineResponse> {
  if (!isTauriRuntime()) return mockArtistTimeline(request);
  return commands.getArtistTimeline(request);
}

export async function listGenreSuggestions(): Promise<string[]> {
  if (!isTauriRuntime()) {
    return mockGenres.map((genre) => genre.name);
  }

  return commands.listGenreSuggestions();
}

export async function listMusicTools(): Promise<MusicToolSummary[]> {
  if (!isTauriRuntime()) {
    return mockMusicTools;
  }

  return commands.listMusicTools();
}

export async function listMusicToolIssues(request: MusicToolIssueRequest): Promise<MusicToolIssueResponse> {
  if (!isTauriRuntime()) {
    const simulateSlowProgress =
      request.toolId === "artists-without-musicbrainz-data" &&
      new URLSearchParams(window.location.search).get("previewToolProgress") ===
        "slow";
    if (simulateSlowProgress) {
      const previewStages: Array<Pick<MusicToolProgress, "percent" | "message">> = [
        {
          percent: 20,
          message: "Scanning local artists and calculating top genres.",
        },
        { percent: 30, message: "Indexing local album identities." },
        { percent: 35, message: "Reading the MusicBrainz artist cache." },
        {
          percent: 45,
          message: "Loading cached MusicBrainz release groups.",
        },
      ];
      for (const stage of previewStages) {
        emitMockMusicToolProgress({
          toolId: request.toolId,
          requestId: request.requestId,
          status: "loading",
          ...stage,
        });
        await new Promise<void>((resolve) => window.setTimeout(resolve, 550));
      }
    }

    const searchText = request.searchText.trim().toLowerCase();
    const tool =
      mockMusicTools.find((item) => item.id === request.toolId) ??
      mockMusicTools[0];
    const filtered = mockMusicToolIssues.filter((issue) => {
      if (issue.toolId !== tool.id) {
        return false;
      }
      if (!searchText) {
        return true;
      }
      return [
        issue.album,
        issue.albumArtistDisplay,
        issue.title,
        issue.canonicalGenre,
        issue.detail,
        issue.value,
        issue.filename,
        issue.filePath,
      ]
        .filter(Boolean)
        .join(" ")
        .toLowerCase()
        .includes(searchText);
    });
    const sorted = [...filtered].sort((left, right) =>
      compareMusicToolIssues(left, right, request.sort.field),
    );
    if (request.sort.direction === "desc") {
      sorted.reverse();
    }
    return {
      tool,
      rows: sorted.slice(request.offset, request.offset + request.limit),
      total: sorted.length,
      limit: request.limit,
      offset: request.offset,
    } satisfies MusicToolIssueResponse;
  }

  return commands.listMusicToolIssues(request);
}

export async function fixMusicToolIssues(input: MusicToolFixRequest): Promise<MusicToolFixSummary> {
  if (!isTauriRuntime()) {
    const requestedIds = new Set(input.issueIds);
    const fixableRows = mockMusicToolIssues.filter(
      (issue) =>
        issue.toolId === "whitespace-anomalies" &&
        issue.toolId === input.toolId &&
        requestedIds.has(issue.id),
    );
    if (input.toolId !== "whitespace-anomalies") {
      throw new Error(
        `No fix action is available for this music tool yet: ${input.toolId}`,
      );
    }

    const compact = (value: string | null | undefined) =>
      value == null ? null : value.replace(/\s+/g, " ");
    const countLabel = (count: number, singular: string, plural: string) =>
      `${count} ${count === 1 ? singular : plural}`;
    const diffs: MusicToolFixDiff[] = fixableRows.flatMap((issue) => {
      const trackCandidates: Array<
        [string, string, string | null | undefined]
      > = [
        ["album_artist_display", "Album artist", issue.albumArtistDisplay],
        ["album", "Album", issue.album],
        ["title", "Track title", issue.title],
        ["canonical_genre", "Canonical genre", issue.canonicalGenre],
        ["file_path", "File path", issue.filePath],
        ["filename", "Filename", issue.filename],
      ];
      const trackChanges = trackCandidates.flatMap(
        ([field, label, before]) => {
          const after = compact(before);
          return before !== after
            ? [{ field, label, before: before ?? null, after }]
            : [];
        },
      );
      const albumCandidates: Array<
        [string, string, string | null | undefined]
      > = [
        ["album_artist_display", "Album artist", issue.albumArtistDisplay],
        ["album", "Album", issue.album],
        ["canonical_genre", "Canonical genre", issue.canonicalGenre],
      ];
      const albumChanges = albumCandidates.flatMap(
        ([field, label, before]) => {
          const after = compact(before);
          return before !== after
            ? [{ field, label, before: before ?? null, after }]
            : [];
        },
      );
      return [
        ...(trackChanges.length > 0
          ? [
              {
                id: `tracks:${issue.trackId}`,
                entityType: "tracks" as const,
                entityId: String(issue.trackId),
                albumId: issue.albumId,
                trackId: issue.trackId,
                label: issue.title ?? issue.filename ?? "Affected track",
                context: [issue.albumArtistDisplay, issue.album]
                  .filter(Boolean)
                  .join(" / "),
                confidence: "high" as const,
                sourceWarning: mockMusicToolSourceWarning,
                changes: trackChanges,
              },
            ]
          : []),
        ...(albumChanges.length > 0
          ? [
              {
                id: `albums:${issue.albumId}`,
                entityType: "albums" as const,
                entityId: issue.albumId,
                albumId: issue.albumId,
                trackId: null,
                label: issue.album ?? "Affected album",
                context: issue.albumArtistDisplay,
                confidence: "high" as const,
                sourceWarning: `Derived app-local album metadata will be updated. ${mockMusicToolSourceWarning}`,
                changes: albumChanges,
              },
            ]
          : []),
      ];
    });
    const repairId =
      input.apply && fixableRows.length > 0
        ? mockMusicToolFixSequence++
        : null;
    if (input.apply) {
      setMockMusicToolIssues(
        mockMusicToolIssues.filter(
          (issue) =>
            !(issue.toolId === input.toolId && requestedIds.has(issue.id)),
        ),
      );
      setMockMusicTools(
        mockMusicTools.map((tool) =>
          tool.id === input.toolId
            ? {
                ...tool,
                issueCount: Math.max(0, tool.issueCount - fixableRows.length),
                albumCount: fixableRows.length > 0 ? 0 : tool.albumCount,
                trackCount: Math.max(0, tool.trackCount - fixableRows.length),
              }
            : tool,
          ),
      );
      if (repairId != null) {
        const now = new Date().toISOString();
        const message = `Compacted whitespace for ${countLabel(fixableRows.length, "track", "tracks")} and ${countLabel(fixableRows.length > 0 ? 1 : 0, "album", "albums")}.`;
        mockMusicToolFixSnapshots.set(repairId, {
          issues: fixableRows.map((issue) => ({ ...issue })),
          diffs,
        });
        mockMusicToolFixHistory = [
          {
            id: repairId,
            toolId: input.toolId,
            toolLabel: "Whitespace anomalies",
            action: "compact-whitespace",
            status: "applied",
            confidence: "high",
            requestedCount: requestedIds.size,
            fixableCount: fixableRows.length,
            affectedAlbumCount: new Set(
              fixableRows.map((issue) => issue.albumId),
            ).size,
            affectedTrackCount: new Set(
              fixableRows
                .map((issue) => issue.trackId)
                .filter((trackId) => trackId != null),
            ).size,
            changedAlbumCount: fixableRows.length > 0 ? 1 : 0,
            changedTrackCount: fixableRows.length,
            diffCount: diffs.length,
            backupPath: null,
            undoBackupPath: null,
            sourceWarning: mockMusicToolSourceWarning,
            message,
            createdAt: now,
            undoneAt: null,
            canUndo: true,
          },
          ...mockMusicToolFixHistory,
        ];
      }
    }

    return {
      repairId,
      toolId: input.toolId,
      action: "compact-whitespace",
      applied: input.apply,
      confidence: "high",
      sourceWarning: mockMusicToolSourceWarning,
      requestedCount: requestedIds.size,
      fixableCount: fixableRows.length,
      affectedAlbumCount: new Set(fixableRows.map((issue) => issue.albumId))
        .size,
      affectedTrackCount: new Set(
        fixableRows
          .map((issue) => issue.trackId)
          .filter((trackId) => trackId != null),
      ).size,
      changedAlbumCount: input.apply && fixableRows.length > 0 ? 1 : 0,
      changedTrackCount: input.apply ? fixableRows.length : 0,
      skippedCount: Math.max(0, requestedIds.size - fixableRows.length),
      backupPath: null,
      message: input.apply
        ? `Compacted whitespace for ${countLabel(fixableRows.length, "track", "tracks")} and ${countLabel(fixableRows.length > 0 ? 1 : 0, "album", "albums")}.`
        : `Preview found ${countLabel(fixableRows.length, "visible issue row", "visible issue rows")} across ${countLabel(diffs.length, "exact affected-row diff", "exact affected-row diffs")}.`,
      diffs,
    } satisfies MusicToolFixSummary;
  }

  return commands.fixMusicToolIssues(input);
}

function matchesIsoDateRange(
  value: string | null | undefined,
  minimum: string | null | undefined,
  maximum: string | null | undefined,
) {
  if (minimum == null && maximum == null) {
    return true;
  }
  if (!value) {
    return false;
  }
  return (minimum == null || value >= minimum) && (maximum == null || value <= maximum);
}

export async function listMusicToolFixHistory(toolId?: string): Promise<MusicToolFixHistoryEntry[]> {
  if (!isTauriRuntime()) {
    return mockMusicToolFixHistory.filter(
      (entry) => !toolId || entry.toolId === toolId,
    );
  }

  return commands.listMusicToolFixHistory(toolId ?? null);
}

export async function undoMusicToolFix(runId: number): Promise<MusicToolUndoSummary> {
  if (!isTauriRuntime()) {
    const index = mockMusicToolFixHistory.findIndex(
      (entry) => entry.id === runId,
    );
    const history = mockMusicToolFixHistory[index];
    const snapshot = mockMusicToolFixSnapshots.get(runId);
    if (!history || history.status !== "applied" || !snapshot) {
      throw new Error("This Music Tool repair is no longer available to undo.");
    }

    const restoredIds = new Set(snapshot.issues.map((issue) => issue.id));
    setMockMusicToolIssues([
      ...mockMusicToolIssues.filter((issue) => !restoredIds.has(issue.id)),
      ...snapshot.issues.map((issue) => ({ ...issue })),
    ]);
    setMockMusicTools(
      mockMusicTools.map((tool) =>
        tool.id === history.toolId
          ? {
              ...tool,
              issueCount: tool.issueCount + snapshot.issues.length,
              albumCount:
                tool.albumCount +
                new Set(snapshot.issues.map((issue) => issue.albumId)).size,
              trackCount:
                tool.trackCount +
                new Set(
                  snapshot.issues
                    .map((issue) => issue.trackId)
                    .filter((trackId) => trackId != null),
                ).size,
            }
          : tool,
      ),
    );
    const countLabel = (count: number, singular: string, plural: string) =>
      `${count} ${count === 1 ? singular : plural}`;
    const message = `Restored ${countLabel(history.changedTrackCount, "track", "tracks")} and ${countLabel(history.changedAlbumCount, "album", "albums")} from repair #${runId}.`;
    const undone: MusicToolFixHistoryEntry = {
      ...history,
      status: "undone",
      message,
      undoneAt: new Date().toISOString(),
      canUndo: false,
    };
    mockMusicToolFixHistory = mockMusicToolFixHistory.map((entry) =>
      entry.id === runId ? undone : entry,
    );
    mockMusicToolFixSnapshots.delete(runId);
    return {
      run: undone,
      restoredAlbumCount: history.changedAlbumCount,
      restoredTrackCount: history.changedTrackCount,
      backupPath: null,
      message,
    } satisfies MusicToolUndoSummary;
  }

  return commands.undoMusicToolFix(runId);
}

export async function listSavedSearches(): Promise<SavedSearch[]> {
  if (!isTauriRuntime()) {
    return normalizeSavedSearchesForClient(mockSavedSearches);
  }

  return normalizeSavedSearchesForClient(
    completed(await commands.listSavedSearches()),
  );
}

export async function saveSearch(name: string, request: BrowseRequest): Promise<SavedSearch> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const saved = {
      id: Date.now(),
      name,
      view: request.view,
      request,
      createdAt: now,
      updatedAt: now,
    } satisfies SavedSearch;
    setMockSavedSearches([saved, ...mockSavedSearches]);
    return normalizeSavedSearchForClient(saved);
  }

  return normalizeSavedSearchForClient(
    completed(await commands.saveSearch({ name, request })),
  );
}

export async function deleteSavedSearch(id: number): Promise<void> {
  if (!isTauriRuntime()) {
    setMockSavedSearches(
      mockSavedSearches.filter((search) => search.id !== id),
    );
    return;
  }

  await commands.deleteSavedSearch(id);
}

export async function listSavedCharts(): Promise<SavedChart[]> {
  if (!isTauriRuntime()) {
    return normalizeSavedChartsForClient(mockSavedCharts);
  }

  return normalizeSavedChartsForClient(
    completed(await commands.listSavedCharts()),
  );
}

export async function saveChart(name: string, config: ChartConfig): Promise<SavedChart> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const saved = {
      id: Date.now(),
      name,
      config,
      createdAt: now,
      updatedAt: now,
    } satisfies SavedChart;
    setMockSavedCharts([saved, ...mockSavedCharts]);
    return normalizeSavedChartForClient(saved);
  }

  return normalizeSavedChartForClient(
    completed(await commands.saveChart({ name, config })),
  );
}

export async function deleteSavedChart(id: number): Promise<void> {
  if (!isTauriRuntime()) {
    setMockSavedCharts(mockSavedCharts.filter((chart) => chart.id !== id));
    return;
  }

  await commands.deleteSavedChart(id);
}

export async function exportSearch(
  request: BrowseRequest,
  format: string,
  includeCalculated: boolean,
  exportColumns: string[] = [],
): Promise<ExportResult> {
  if (!isTauriRuntime()) {
    return finalizeExport({
      path: `Preview runtime export.${format}`,
      format,
      rowCount: mockRows.filter((row) =>
        request.view === "tracks" ? row.trackId !== null : row.trackId === null,
      ).length,
    } satisfies RawExportResult);
  }

  return finalizeExport(
    await commands.exportSearch({ request, format, includeCalculated, exportColumns }),
  );
}

export async function exportArtistChart(
  request: ArtistChartRequest,
  format: string,
): Promise<ExportResult> {
  if (!isTauriRuntime()) {
    return finalizeExport({
      path: `Preview runtime artist export.${format}`,
      format,
      rowCount: 0,
    } satisfies RawExportResult);
  }

  return finalizeExport(await commands.exportArtistChart({ request, format }));
}

export async function exportMusicToolIssues(
  request: MusicToolIssueRequest,
  format: string,
): Promise<ExportResult> {
  if (!isTauriRuntime()) {
    const normalizedSearch = request.searchText.trim().toLowerCase();
    const rowCount = mockMusicToolIssues.filter((issue) => {
      if (issue.toolId !== request.toolId) {
        return false;
      }
      if (!normalizedSearch) {
        return true;
      }
      return [
        issue.album,
        issue.albumArtistDisplay,
        issue.title,
        issue.canonicalGenre,
        issue.detail,
        issue.value,
        issue.filename,
        issue.filePath,
      ]
        .filter(Boolean)
        .join(" ")
        .toLowerCase()
        .includes(normalizedSearch);
    }).length;
    return finalizeExport({
      path: `Preview runtime tools export.${format}`,
      format,
      rowCount,
    } satisfies RawExportResult);
  }

  return finalizeExport(
    await commands.exportMusicToolIssues({ request, format }),
  );
}

export async function exportMusicBrainzArtistReleases(
  request: Omit<MusicBrainzArtistExportRequest, "format">,
  format: string,
): Promise<ExportResult> {
  const visibleRows = request.rows.filter((row) => row.status !== "excluded");

  if (!isTauriRuntime()) {
    return finalizeExport({
      path: `Preview runtime MusicBrainz artist export.${format}`,
      format,
      rowCount: visibleRows.length,
    } satisfies RawExportResult);
  }

  return finalizeExport(
    await commands.exportMusicbrainzArtistReleases({ ...request, rows: visibleRows, format }),
  );
}

export async function listenToImportProgress(
  handler: (progress: ImportProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockImportProgressHandlers.add(handler);
    return (() => mockImportProgressHandlers.delete(handler)) satisfies UnlistenFn;
  }

  return events.importProgress.listen((event) => {
    handler(event.payload);
  });
}

export async function listenToDeemixDownloadProgress(
  handler: (progress: DeemixAlbumDownloadProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockDeemixDownloadProgressHandlers.add(handler);
    return (() => {
      mockDeemixDownloadProgressHandlers.delete(handler);
    }) satisfies UnlistenFn;
  }

  return events.deemixDownloadProgress.listen((event) => {
      handler(event.payload);
    });
}

export async function listenToSoulseekConnection(
  handler: (snapshot: SoulseekConnectionSnapshot) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return (() => undefined) satisfies UnlistenFn;
  return events.musicLibrarySoulseekConnection.listen((event) => {
    handler(event.payload);
  });
}

export async function listenToSoulseekTransfers(
  handler: (snapshot: SoulseekTransferQueue) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockSoulseekTransferHandlers.add(handler);
    return (() => mockSoulseekTransferHandlers.delete(handler)) satisfies UnlistenFn;
  }
  return events.musicLibrarySoulseekTransfers.listen((event) => {
    handler(event.payload);
  });
}

export async function listenToSoulseekLocalShares(
  handler: (snapshot: SoulseekLocalShares) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return (() => undefined) satisfies UnlistenFn;
  return events.musicLibrarySoulseekLocalShares.listen((event) => {
    handler(event.payload);
  });
}

export async function listenToSoulseekUploads(
  handler: (snapshot: SoulseekUploadQueue) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return (() => undefined) satisfies UnlistenFn;
  return events.musicLibrarySoulseekUploads.listen((event) => {
    handler(event.payload);
  });
}

export async function listenToUsenetTransfers(
  handler: (queue: UsenetTransferQueue) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockUsenetTransferHandlers.add(handler);
    return () => mockUsenetTransferHandlers.delete(handler);
  }
  return events.musicLibraryUsenetTransfers.listen((event) => {
    handler(event.payload);
  });
}

export async function listenToCoverImportProgress(
  handler: (progress: CoverImportProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return (() => undefined) satisfies UnlistenFn;
  }

  return events.coverImportProgress.listen((event) => {
    handler(event.payload);
  });
}

export async function listenToMusicBrainzOriginCountryImportProgress(
  handler: (progress: MusicBrainzOriginCountryImportProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockOriginProgressHandlers.add(handler);
    return (() => {
      mockOriginProgressHandlers.delete(handler);
    }) satisfies UnlistenFn;
  }

  return events.musicbrainzOriginCountryImportProgress.listen((event) => {
      handler(event.payload);
    });
}

export async function listenToMusicBrainzArtistInfoImportProgress(
  handler: (progress: MusicBrainzArtistInfoImportProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockArtistInfoProgressHandlers.add(handler);
    return (() => {
      mockArtistInfoProgressHandlers.delete(handler);
    }) satisfies UnlistenFn;
  }

  return events.musicbrainzArtistInfoImportProgress.listen((event) => {
      handler(event.payload);
    });
}

export async function listenToMusicToolProgress(
  handler: (progress: MusicToolProgress) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockMusicToolProgressHandlers.add(handler);
    return (() => {
      mockMusicToolProgressHandlers.delete(handler);
    }) satisfies UnlistenFn;
  }

  return events.musicToolProgress.listen((event) => {
    handler(event.payload);
  });
}

function expandGenreFilterKeys(values: string[]) {
  const keys: string[] = [];
  values.forEach((value) => {
    const key = normalizeGenreKey(value);
    if (key === "unknown") {
      return;
    }
    if (isScoreGenreGroupAlias(key)) {
      scoreGenreGroup.forEach((genre) => addUnique(keys, genre));
    } else {
      addUnique(keys, key);
    }
  });
  return keys;
}

function isScoreGenreGroupAlias(value: string) {
  return value === "score" || value === "scores";
}

function addUnique(values: string[], value: string) {
  if (!values.includes(value)) {
    values.push(value);
  }
}

function isMissingText(value: string | null) {
  return (value ?? "").trim() === "";
}

function normalizePercentFilter(value: number | null | undefined) {
  if (value == null || !Number.isFinite(value)) {
    return null;
  }
  return value > 1
    ? Math.min(1, Math.max(0, value / 100))
    : Math.min(1, Math.max(0, value));
}

function matchesNumberRange(
  value: number | null | undefined,
  minimum: number | null | undefined,
  maximum: number | null | undefined,
) {
  if (minimum == null && maximum == null) {
    return true;
  }
  if (value == null || !Number.isFinite(value)) {
    return false;
  }
  return (
    (minimum == null || value >= minimum) &&
    (maximum == null || value <= maximum)
  );
}

function matchesIsoWeekRange(
  weekKey: string | null | undefined,
  year: number | null | undefined,
  week: number | null | undefined,
  minimum: string | null | undefined,
  maximum: string | null | undefined,
) {
  if (!minimum && !maximum) return true;
  const value =
    weekKey ??
    (year == null || week == null
      ? null
      : `${year.toString().padStart(4, "0")}-W${week.toString().padStart(2, "0")}`);
  if (!value) return false;
  return (!minimum || value >= minimum) && (!maximum || value <= maximum);
}

function normalizedArtistInfoValue(value: string | null | undefined) {
  return (value ?? "").trim().toLowerCase();
}

function hasYearRange(
  minimum: number | null | undefined,
  maximum: number | null | undefined,
) {
  return minimum != null || maximum != null;
}

function artistInfoEnded(info: MusicBrainzArtistInfoFields) {
  return (
    Boolean(info.musicBrainzEnded) ||
    info.musicBrainzEndYear != null ||
    Boolean(info.musicBrainzEndDate?.trim())
  );
}

function matchesArtistInfoFilters(
  info: MusicBrainzArtistInfoFields,
  filters: BrowseFilters,
) {
  const artistType = normalizedArtistInfoValue(info.musicBrainzArtistType);
  const artistGender = normalizedArtistInfoValue(info.musicBrainzGender);
  const typeFilter = normalizedArtistInfoValue(filters.artistType);
  const genderFilter = normalizedArtistInfoValue(filters.artistGender);
  const bornRange = hasYearRange(
    filters.artistBornYearFrom,
    filters.artistBornYearTo,
  );
  const diedRange = hasYearRange(
    filters.artistDiedYearFrom,
    filters.artistDiedYearTo,
  );
  const foundedRange = hasYearRange(
    filters.artistFoundedYearFrom,
    filters.artistFoundedYearTo,
  );
  const dissolvedRange = hasYearRange(
    filters.artistDissolvedYearFrom,
    filters.artistDissolvedYearTo,
  );

  return (
    (!typeFilter || artistType === typeFilter) &&
    (!genderFilter || artistGender === genderFilter) &&
    (!bornRange ||
      (artistType === "person" &&
        matchesNumberRange(
          info.musicBrainzBeginYear,
          filters.artistBornYearFrom,
          filters.artistBornYearTo,
        ))) &&
    (!filters.artistDied ||
      (artistType === "person" && artistInfoEnded(info))) &&
    (!diedRange ||
      (artistType === "person" &&
        matchesNumberRange(
          info.musicBrainzEndYear,
          filters.artistDiedYearFrom,
          filters.artistDiedYearTo,
        ))) &&
    (!foundedRange ||
      (artistType === "group" &&
        matchesNumberRange(
          info.musicBrainzBeginYear,
          filters.artistFoundedYearFrom,
          filters.artistFoundedYearTo,
        ))) &&
    (!filters.artistDissolved ||
      (artistType === "group" && artistInfoEnded(info))) &&
    (!dissolvedRange ||
      (artistType === "group" &&
        matchesNumberRange(
          info.musicBrainzEndYear,
          filters.artistDissolvedYearFrom,
          filters.artistDissolvedYearTo,
        )))
  );
}

function matchesMinuteRange(
  seconds: number | null | undefined,
  minimumMinutes: number | null | undefined,
  maximumMinutes: number | null | undefined,
) {
  return matchesNumberRange(
    seconds,
    minimumMinutes == null ? null : Math.round(minimumMinutes * 60),
    maximumMinutes == null ? null : Math.round(maximumMinutes * 60),
  );
}

function matchesTrackRatingRange(
  row: BrowseRow,
  isTracks: boolean,
  minimum: number | null | undefined,
  maximum: number | null | undefined,
) {
  if (minimum == null && maximum == null) {
    return true;
  }

  const minimumPoints = minimum == null ? null : minimum * 20;
  const maximumPoints = maximum == null ? null : maximum * 20;
  if (isTracks) {
    return matchesNumberRange(
      row.normalizedRating,
      minimumPoints,
      maximumPoints,
    );
  }

  const albumTracks = mockRows.filter(
    (track) => track.trackId != null && track.albumId === row.albumId,
  );
  if (albumTracks.length === 0) {
    return true;
  }
  return albumTracks.some((track) =>
    matchesNumberRange(track.normalizedRating, minimumPoints, maximumPoints),
  );
}

function matchesMissingFields(
  row: BrowseRow,
  isTracks: boolean,
  fields: string[],
) {
  return fields.every((field) => {
    switch (field) {
      case "album":
        return isMissingText(row.album);
      case "albumArtist":
        return isMissingText(row.albumArtistDisplay);
      case "genre":
        return isMissingText(row.canonicalGenre);
      case "year":
        return row.year == null;
      case "billboard":
        return row.billboardRank == null;
      case "billboardSingle":
        return isTracks ? row.billboardSingleRank == null : true;
      case "billboardSingleDebut":
        return isTracks ? row.billboardSingleDebutDate == null : true;
      case "vgLista":
        return row.vgListaRank == null;
      case "vgListaDebut":
        return row.vgListaDebutWeekKey == null;
      case "officialUk":
        return row.officialUkRank == null;
      case "officialUkDebut":
        return row.officialUkDebutWeekKey == null;
      case "tiISkuddet":
        return isTracks ? row.tiISkuddetRank == null : true;
      case "tiISkuddetDebut":
        return isTracks ? row.tiISkuddetDebutWeekKey == null : true;
      case "norsktoppen":
        return isTracks ? row.norsktoppenRank == null : true;
      case "norsktoppenDebut":
        return isTracks ? row.norsktoppenDebutWeekKey == null : true;
      case "rating":
        return isTracks
          ? row.normalizedRating == null
          : row.effectiveAlbumRating == null;
      case "time":
        return isTracks
          ? row.trackSeconds == null
          : (row.totalSeconds ?? 0) <= 0;
      default:
        return true;
    }
  });
}

function compareBrowseRows(left: BrowseRow, right: BrowseRow, field: string) {
  const leftValue = browseSortValue(left, field);
  const rightValue = browseSortValue(right, field);
  if (typeof leftValue === "string" || typeof rightValue === "string") {
    return String(leftValue).localeCompare(String(rightValue));
  }
  return (leftValue ?? 0) - (rightValue ?? 0);
}

function browseSortValue(row: BrowseRow, field: string) {
  switch (field) {
    case "playCount":
      return row.playCount ?? 0;
    case "title":
      return row.title?.toLowerCase() ?? "";
    case "displayArtist":
      return row.displayArtist?.toLowerCase() ?? "";
    case "artist":
      return row.albumArtistDisplay?.toLowerCase() ?? "";
    case "year":
      return row.year;
    case "genre":
      return row.canonicalGenre?.toLowerCase() ?? "";
    case "originCountry":
      return (
        row.originCountryName ||
        row.originCountryCode ||
        ""
      ).toLowerCase();
    case "billboardRank":
      return row.billboardRank;
    case "billboardSingleRank":
      return row.billboardSingleRank;
    case "billboardSingleDebut":
      return row.billboardSingleDebutDate;
    case "vgListaRank":
      return row.vgListaRank;
    case "vgListaDebut":
      return row.vgListaDebutWeekKey;
    case "officialUkRank":
      return row.officialUkRank;
    case "officialUkDebut":
      return row.officialUkDebutWeekKey;
    case "tiISkuddetRank":
      return row.tiISkuddetRank;
    case "tiISkuddetDebut":
      return row.tiISkuddetDebutWeekKey;
    case "norsktoppenRank":
      return row.norsktoppenRank;
    case "norsktoppenDebut":
      return row.norsktoppenDebutWeekKey;
    case "trackRating":
      return row.normalizedRating;
    case "bitrate":
      return row.trackId == null ? row.minBitrateKbps : row.bitrateKbps;
    case "time":
      return row.trackSeconds;
    case "trackNumber":
      return (row.discNumber ?? 0) * 10000 + (row.trackNumber ?? 0);
    case "totalMinutes":
      return row.totalSeconds;
    case "trackCount":
      return row.totalTracks;
    case "albumRating":
      return row.effectiveAlbumRating;
    case "ratingCompleteness":
      return row.ratingCompleteness;
    case "lovedTracks":
      return row.lovedTracks;
    case "ae":
      return row.aeRatio;
    case "tmoe":
      return row.tmoeSeconds;
    case "albumScore":
      return row.albumScore;
    default:
      return row.album?.toLowerCase() ?? "";
  }
}

function compareArtists(
  left: ArtistSummary,
  right: ArtistSummary,
  field: string,
) {
  const leftValue = artistSortValue(left, field);
  const rightValue = artistSortValue(right, field);
  if (typeof leftValue === "string" || typeof rightValue === "string") {
    return String(leftValue).localeCompare(String(rightValue));
  }
  return (leftValue ?? 0) - (rightValue ?? 0);
}

function artistSortValue(artist: ArtistSummary, field: string) {
  switch (field) {
    case "addedAt":
      return artist.addedAt ?? "";
    case "albumCount":
      return artist.albumCount;
    case "trackCount":
      return artist.trackCount;
    case "lovedTracks":
      return artist.lovedTracks;
    case "totalMinutes":
      return artist.totalSeconds;
    case "averageCompleteness":
      return artist.averageRatingCompleteness;
    case "averageRating":
      return artist.averageAlbumRating;
    case "averageScore":
      return artist.averageAlbumScore;
    case "firstYear":
      return artist.firstYear;
    case "lastYear":
      return artist.lastYear;
    case "topGenre":
      return artist.topGenre ?? "";
    case "originCountry":
      return (
        artist.originCountryName ||
        artist.originCountryCode ||
        ""
      ).toLowerCase();
    default:
      return artist.name.toLowerCase();
  }
}

function compareGenres(left: GenreSummary, right: GenreSummary, field: string) {
  const leftValue = genreSortValue(left, field);
  const rightValue = genreSortValue(right, field);
  if (typeof leftValue === "string" || typeof rightValue === "string") {
    return String(leftValue).localeCompare(String(rightValue));
  }
  return (leftValue ?? 0) - (rightValue ?? 0);
}

function genreSortValue(genre: GenreSummary, field: string) {
  switch (field) {
    case "albumCount":
      return genre.albumCount;
    case "trackCount":
      return genre.trackCount;
    case "lovedTracks":
      return genre.lovedTracks;
    case "totalMinutes":
      return genre.totalSeconds;
    case "averageCompleteness":
      return genre.averageRatingCompleteness;
    case "averageRating":
      return genre.averageAlbumRating;
    case "averageScore":
      return genre.averageAlbumScore;
    case "firstYear":
      return genre.firstYear;
    case "lastYear":
      return genre.lastYear;
    case "topArtist":
      return genre.topArtist ?? "";
    default:
      return genre.name.toLowerCase();
  }
}

function compareMusicToolIssues(
  left: MusicToolIssueRow,
  right: MusicToolIssueRow,
  field: string,
) {
  const leftValue = musicToolIssueSortValue(left, field);
  const rightValue = musicToolIssueSortValue(right, field);
  if (typeof leftValue === "string" || typeof rightValue === "string") {
    return String(leftValue).localeCompare(String(rightValue));
  }
  return (leftValue ?? 0) - (rightValue ?? 0);
}

function musicToolIssueSortValue(issue: MusicToolIssueRow, field: string) {
  switch (field) {
    case "artist":
      return issue.albumArtistDisplay?.toLowerCase() ?? "";
    case "year":
      return issue.year;
    case "title":
      return issue.title?.toLowerCase() ?? "";
    case "severity":
      return issue.severity;
    case "value":
      return issue.value?.toLowerCase() ?? "";
    case "filename":
      return issue.filename?.toLowerCase() ?? "";
    case "detail":
      return issue.detail.toLowerCase();
    default:
      return issue.album?.toLowerCase() ?? "";
  }
}


export async function listenToCatalogRevision(handler: (revision: string) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => undefined;
  return events.catalogRevisionChanged.listen((event) => handler(event.payload));
}

export async function acknowledgeCatalogRevision(revision: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await commands.acknowledgeCatalogRevision(revision);
}

export async function listenToMusicDoctorSync(handler: (result: MusicDoctorSyncResult) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => undefined;
  return events.musicDoctorSyncCompleted.listen((event) => handler(event.payload));
}

export async function listenToMusicBrainzOverlaySync(handler: (result: MusicBrainzOverlaySyncResult) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => undefined;
  return events.musicbrainzOverlaySyncCompleted.listen((event) => handler(event.payload));
}

const mockCompletionHandlers = new Set<(status: LibraryCompletionVerificationStatus) => void>();
const mockArtistCompletionHandlers = new Set<(status: LibraryCompletionArtistVerificationStatus) => void>();
let mockCompletionTimer: ReturnType<typeof setTimeout> | null = null;

function scheduleMockCompletionProgress() {
  for (const [kind, status, offset] of [["albumVerification", mockLibraryCompletionVerificationStatus, 10000], ["artistVerification", mockLibraryCompletionArtistVerificationStatus, 20000]] as const) {
    const batch=status.batch;
    if (batch) previewActivity(kind,batch.label,batch.state === "completed" && batch.failedCount > 0 ? "failed" : batch.state,batch.completedCount,batch.totalCount,true,offset+batch.id);
  }
  mockCompletionHandlers.forEach(handler => handler(mockLibraryCompletionVerificationStatus));
  mockArtistCompletionHandlers.forEach(handler => handler(mockLibraryCompletionArtistVerificationStatus));
  if (mockCompletionTimer !== null) return;
  if (mockLibraryCompletionVerificationStatus.batch?.state !== "running" &&
      mockLibraryCompletionArtistVerificationStatus.batch?.state !== "running") return;
  mockCompletionTimer = setTimeout(() => {
    mockCompletionTimer = null;
    advanceMockLibraryCompletionVerification();
    advanceMockLibraryCompletionArtistVerification();
    mockCompletionHandlers.forEach((handler) => handler(mockLibraryCompletionVerificationStatus));
    mockArtistCompletionHandlers.forEach((handler) => handler(mockLibraryCompletionArtistVerificationStatus));
    scheduleMockCompletionProgress();
  }, 1_500);
}

export async function listenToLibraryCompletionVerification(handler: (status: LibraryCompletionVerificationStatus) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockCompletionHandlers.add(handler);
    scheduleMockCompletionProgress();
    return () => { mockCompletionHandlers.delete(handler); };
  }
  return events.libraryCompletionVerificationProgress.listen((event) => handler(event.payload));
}

export async function listenToArtistCompletionVerification(handler: (status: LibraryCompletionArtistVerificationStatus) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    mockArtistCompletionHandlers.add(handler);
    scheduleMockCompletionProgress();
    return () => { mockArtistCompletionHandlers.delete(handler); };
  }
  return events.artistCompletionVerificationProgress.listen((event) => handler(event.payload));
}

registerPreviewControl("albumVerification", async action => {
  const batch=mockLibraryCompletionVerificationStatus.batch;
  if (!batch) return;
  if (action === "cancel") {
    mockLibraryCompletionVerificationStatus={...mockLibraryCompletionVerificationStatus,batch:{...batch,state:"completed"}};
    mockCompletionHandlers.forEach(handler=>handler(mockLibraryCompletionVerificationStatus));
  } else if (action === "retry" && batch.failedCount === 0 && batch.queuedCount + batch.checkingCount > 0) {
    mockLibraryCompletionVerificationStatus={...mockLibraryCompletionVerificationStatus,batch:{...batch,state:"running",completedAt:null}};
    scheduleMockCompletionProgress();
  } else if (action === "retry") await retryLibraryCompletionVerificationFailures(batch.id);
  else await setLibraryCompletionVerificationState({batchId:batch.id,state:action==="pause"?"paused":"running"});
});
registerPreviewControl("artistVerification", async action => {
  const batch=mockLibraryCompletionArtistVerificationStatus.batch;
  if (!batch) return;
  if (action === "cancel") {
    mockLibraryCompletionArtistVerificationStatus={...mockLibraryCompletionArtistVerificationStatus,batch:{...batch,state:"completed"}};
    mockArtistCompletionHandlers.forEach(handler=>handler(mockLibraryCompletionArtistVerificationStatus));
  } else if (action === "retry" && batch.failedCount === 0 && batch.queuedCount + batch.checkingCount > 0) {
    mockLibraryCompletionArtistVerificationStatus={...mockLibraryCompletionArtistVerificationStatus,batch:{...batch,state:"running",completedAt:null}};
    scheduleMockCompletionProgress();
  } else if (action === "retry") await retryLibraryCompletionArtistVerificationFailures(batch.id);
  else await setLibraryCompletionArtistVerificationState({batchId:batch.id,state:action==="pause"?"paused":"running"});
});
