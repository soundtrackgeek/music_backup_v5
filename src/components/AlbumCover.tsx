import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
} from "react";
import type {
  CSSProperties,
  ReactNode,
} from "react";
import { createPortal } from "react-dom";

import { getAlbumCoverUrl } from "../backend";
import { useArtworkRevision, type ThumbnailSize } from "../backend/artwork";
import { isTauriRuntime } from "../backend/tauriClient";
import type { BrowseRow } from "../types";

export type AlbumCoverSource = Pick<
  BrowseRow,
  "album" | "albumId" | "coverPath"
>;

const COVER_PREVIEW_SIZE = 300;
const COVER_PREVIEW_GAP = 16;
const COVER_PREVIEW_MARGIN = 16;
const COVER_PREVIEW_HIDE_DELAY = 55;
const COVER_PREVIEW_EXIT_DURATION = 180;

type CoverPreviewRequest = {
  caption: string | null;
  id: string;
  imageUrl: string | null;
  initial: string;
  label: string;
  left: number;
  portalTarget: Element;
  size: number;
  top: number;
};

type CoverPreviewState = CoverPreviewRequest & {
  visible: boolean;
};

type CoverPreviewContextValue = {
  hidePreview: (id: string) => void;
  showPreview: (preview: CoverPreviewRequest) => void;
};

const CoverPreviewContext = createContext<CoverPreviewContextValue | null>(
  null,
);

function albumInitial(row: AlbumCoverSource | null) {
  return row?.album?.trim().slice(0, 1).toUpperCase() || "A";
}

function isDirectCoverUrl(coverPath: string) {
  return /^(?:blob:|data:|https?:\/\/)/i.test(coverPath)
    || (coverPath.startsWith("/") && !isTauriRuntime());
}

function coverPreviewPosition(element: HTMLElement, hasCaption: boolean) {
  const bounds = element.getBoundingClientRect();
  const size = Math.max(
    1,
    Math.min(
      COVER_PREVIEW_SIZE,
      window.innerWidth - COVER_PREVIEW_MARGIN * 2,
      window.innerHeight - COVER_PREVIEW_MARGIN * 2,
    ),
  );
  const previewHeight = size + (hasCaption ? 44 : 0);
  const preferredRight = bounds.right + COVER_PREVIEW_GAP;
  const preferredLeft = bounds.left - size - COVER_PREVIEW_GAP;
  const left =
    preferredRight + size <= window.innerWidth - COVER_PREVIEW_MARGIN
      ? preferredRight
      : preferredLeft >= COVER_PREVIEW_MARGIN
        ? preferredLeft
        : Math.max(
            COVER_PREVIEW_MARGIN,
            Math.min(
              preferredRight,
              window.innerWidth - size - COVER_PREVIEW_MARGIN,
            ),
          );
  const centeredTop = bounds.top + (bounds.height - previewHeight) / 2;
  const top = Math.max(
    COVER_PREVIEW_MARGIN,
    Math.min(
      centeredTop,
      window.innerHeight - previewHeight - COVER_PREVIEW_MARGIN,
    ),
  );

  return { left, size, top };
}

export function AlbumCoverPreviewProvider({
  children,
}: {
  children: ReactNode;
}) {
  const [preview, setPreview] = useState<CoverPreviewState | null>(null);
  const mountedRef = useRef(true);
  const hideTimerRef = useRef<number | null>(null);
  const removeTimerRef = useRef<number | null>(null);

  const clearPreviewTimers = useCallback(() => {
    if (hideTimerRef.current !== null) {
      window.clearTimeout(hideTimerRef.current);
      hideTimerRef.current = null;
    }
    if (removeTimerRef.current !== null) {
      window.clearTimeout(removeTimerRef.current);
      removeTimerRef.current = null;
    }
  }, []);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      clearPreviewTimers();
    };
  }, [clearPreviewTimers]);

  const showPreview = useCallback(
    (nextPreview: CoverPreviewRequest) => {
      if (!mountedRef.current) {
        return;
      }
      clearPreviewTimers();
      setPreview({ ...nextPreview, visible: true });
    },
    [clearPreviewTimers],
  );

  const hidePreview = useCallback((id: string) => {
    if (!mountedRef.current) {
      return;
    }
    if (hideTimerRef.current !== null) {
      window.clearTimeout(hideTimerRef.current);
    }
    hideTimerRef.current = window.setTimeout(() => {
      hideTimerRef.current = null;
      if (!mountedRef.current) {
        return;
      }
      setPreview((current) =>
        current?.id === id ? { ...current, visible: false } : current,
      );
      removeTimerRef.current = window.setTimeout(() => {
        removeTimerRef.current = null;
        if (!mountedRef.current) {
          return;
        }
        setPreview((current) => (current?.id === id ? null : current));
      }, COVER_PREVIEW_EXIT_DURATION);
    }, COVER_PREVIEW_HIDE_DELAY);
  }, []);

  const contextValue = useMemo(
    () => ({ hidePreview, showPreview }),
    [hidePreview, showPreview],
  );
  const previewStyle = preview
    ? ({
        width: `${preview.size}px`,
        height: `${preview.size + (preview.caption ? 44 : 0)}px`,
        transform: `translate3d(${preview.left}px, ${preview.top}px, 0) scale(${
          preview.visible ? 1 : 0.965
        })`,
      } satisfies CSSProperties)
    : undefined;

  return (
    <CoverPreviewContext.Provider value={contextValue}>
      {children}
      {preview && typeof document !== "undefined"
        ? createPortal(
            <div
              className={`album-cover-preview${
                preview.visible ? " is-visible" : ""
              }${preview.caption ? " with-caption" : ""}`}
              style={previewStyle}
              data-album-cover={preview.label}
              aria-hidden="true"
            >
              <div
                className="album-cover-preview-art"
                key={`${preview.id}:${preview.imageUrl ?? "fallback"}`}
                style={{ height: `${preview.size}px` }}
              >
                {preview.imageUrl ? (
                  <img src={preview.imageUrl} alt="" draggable={false} decoding="async" />
                ) : (
                  <span>{preview.initial}</span>
                )}
              </div>
              {preview.caption ? (
                <div className="album-cover-preview-caption">
                  {preview.caption}
                </div>
              ) : null}
            </div>,
            preview.portalTarget,
          )
        : null}
    </CoverPreviewContext.Provider>
  );
}

export function AlbumCover({
  row,
  className = "",
  decorative = true,
  previewOnHover = false,
  previewCaption = null,
  size,
}: {
  row: AlbumCoverSource | null;
  className?: string;
  decorative?: boolean;
  previewOnHover?: boolean;
  previewCaption?: string | null;
  size?: ThumbnailSize;
}) {
  const [imageFailed, setImageFailed] = useState(false);
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const [previewImageUrl, setPreviewImageUrl] = useState<string | null>(null);
  const [previewActive, setPreviewActive] = useState(false);
  const revision = useArtworkRevision();
  const coverPreview = useContext(CoverPreviewContext);
  const coverRef = useRef<HTMLSpanElement | null>(null);
  const previewActiveRef = useRef(false);
  const previewId = useId();
  const coverPath = row?.coverPath ?? null;
  const albumId = row?.albumId ?? null;
  const thumbnailSize = size ?? (/cover-(?:mini|list)/.test(className) ? 96 : /album-cover-large|artist-album-expanded-art/.test(className) ? 600 : 300);

  useEffect(() => {
    setImageFailed(false);
    setImageUrl(null);
    setPreviewImageUrl(null);
    if (!albumId || !coverPath) {
      return;
    }

    if (isDirectCoverUrl(coverPath)) {
      setImageUrl(coverPath);
      return;
    }

    let cancelled = false;
    void getAlbumCoverUrl(albumId, thumbnailSize).then((nextImageUrl) => {
      if (!cancelled) {
        setImageUrl(nextImageUrl);
      }
    });

    return () => {
      cancelled = true;
    };
  }, [albumId, coverPath, thumbnailSize, revision]);

  const displayImageUrl = imageFailed ? null : imageUrl;
  const label = row?.album ? `${row.album} cover` : "Album cover";
  const initial = albumInitial(row);
  const classes = [
    "cover-placeholder",
    displayImageUrl ? "cover-image" : "",
    previewOnHover ? "cover-preview-trigger" : "",
    className,
  ]
    .filter(Boolean)
    .join(" ");

  const showHoverPreview = useCallback(
    (element: HTMLElement) => {
      if (!previewOnHover || !coverPreview) {
        return;
      }
      coverPreview.showPreview({
        caption: previewCaption,
        id: previewId,
        imageUrl: displayImageUrl ? previewImageUrl ?? displayImageUrl : null,
        initial,
        label,
        portalTarget: document.fullscreenElement ?? document.body,
        ...coverPreviewPosition(element, Boolean(previewCaption)),
      });
    },
    [
      coverPreview,
      displayImageUrl,
      previewImageUrl,
      initial,
      label,
      previewCaption,
      previewId,
      previewOnHover,
    ],
  );

  useEffect(() => {
    if (previewActiveRef.current && coverRef.current) {
      showHoverPreview(coverRef.current);
    }
  }, [showHoverPreview]);

  useEffect(() => {
    if (!previewActive || !albumId || !coverPath || isDirectCoverUrl(coverPath) || thumbnailSize !== 96) return;
    let cancelled = false;
    void getAlbumCoverUrl(albumId, 300).then((url) => {
      if (!cancelled) setPreviewImageUrl(url);
    });
    return () => { cancelled = true; };
  }, [previewActive, albumId, coverPath, thumbnailSize, revision]);

  useEffect(
    () => () => {
      if (previewActiveRef.current) {
        previewActiveRef.current = false;
        coverPreview?.hidePreview(previewId);
      }
    },
    [coverPreview, previewId],
  );

  function handleMouseEnter() {
    previewActiveRef.current = true;
    setPreviewActive(true);
    if (coverRef.current) {
      showHoverPreview(coverRef.current);
    }
  }

  function handleMouseLeave() {
    previewActiveRef.current = false;
    setPreviewActive(false);
    coverPreview?.hidePreview(previewId);
  }

  return (
    <span
      ref={coverRef}
      className={classes}
      aria-hidden={decorative ? "true" : undefined}
      onMouseEnter={previewOnHover ? handleMouseEnter : undefined}
      onMouseLeave={previewOnHover ? handleMouseLeave : undefined}
    >
      {displayImageUrl ? (
        <img
          src={displayImageUrl}
          alt={decorative ? "" : label}
          loading="lazy"
          decoding="async"
          onError={() => setImageFailed(true)}
        />
      ) : (
        <span>{initial}</span>
      )}
    </span>
  );
}
