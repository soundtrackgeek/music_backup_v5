import { SonicAnalysisPanel } from "../../components/SonicAnalysisPanel";
import { SonicAlbumPanel } from "../../components/SonicAlbumPanel";
import { SonicTimelinePanel } from "../../components/SonicTimelinePanel";
import { ScoreCreditsPanel } from "../../components/ScoreCreditsPanel";
import { TransitionRegion } from "../../components/TransitionRegion";
import { AlbumDetailPanel } from "./AlbumPanels";
import type { AppModel } from "../../app/useAppController";
export function AlbumsDetails({
  model,
}: {
  model: Pick<
    AppModel,
    | "selectedAlbum"
    | "albumTracksResponse"
    | "isAlbumTracksLoading"
    | "albumIncludeCalculated"
    | "setAlbumIncludeCalculated"
    | "albumExportResult"
    | "runAlbumExport"
    | "settings"
    | "openTimelineAlbum"
    | "openScoreCreditPerson"
  >;
}) {
  const {
    selectedAlbum,
    albumTracksResponse,
    isAlbumTracksLoading,
    albumIncludeCalculated,
    setAlbumIncludeCalculated,
    albumExportResult,
    runAlbumExport,
    settings,
    openTimelineAlbum,
    openScoreCreditPerson,
  } = model;
  return (
    <TransitionRegion>
      {selectedAlbum && <ScoreCreditsPanel key={`tmdb:${selectedAlbum.albumId}`} albumId={selectedAlbum.albumId} onOpenPerson={openScoreCreditPerson} />}
      {selectedAlbum && <SonicAnalysisPanel key={selectedAlbum.albumId} albumId={selectedAlbum.albumId} onOpenAlbum={openTimelineAlbum} />}
      {selectedAlbum && <SonicAlbumPanel key={`sonic-album:${selectedAlbum.albumId}`} albumId={selectedAlbum.albumId} onOpenAlbum={openTimelineAlbum} />}
      {selectedAlbum && <SonicTimelinePanel albumId={selectedAlbum.albumId} />}
      <AlbumDetailPanel
        album={selectedAlbum}
        tracks={albumTracksResponse}
        isLoading={isAlbumTracksLoading}
        includeCalculated={albumIncludeCalculated}
        onIncludeCalculatedChange={(value) => setAlbumIncludeCalculated(value)}
        exportResult={albumExportResult}
        onExport={runAlbumExport}
        countryFlagDisplay={settings.countryFlagDisplay}
      />
    </TransitionRegion>
  );
}
