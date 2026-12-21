import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { DeemixSettingsPanel } from "./DeemixSettingsPanel";
import { resetDeemixAvailabilityForTests } from "../app/deemixAvailability";

const deleteDeemixArl = vi.fn();
const getDeemixCredentialStatus = vi.fn();
const saveDeemixArl = vi.fn();
const selectDeemixDownloadDirectory = vi.fn();
const testDeemixConnection = vi.fn();
const getDeemixPublicApiStatus = vi.fn();

vi.mock("../backend", () => ({
  deleteDeemixArl: (...args: unknown[]) => deleteDeemixArl(...args),
  getDeemixCredentialStatus: (...args: unknown[]) =>
    getDeemixCredentialStatus(...args),
  getDeemixPublicApiStatus: (...args: unknown[]) =>
    getDeemixPublicApiStatus(...args),
  isTauriRuntime: () => true,
  saveDeemixArl: (...args: unknown[]) => saveDeemixArl(...args),
  selectDeemixDownloadDirectory: (...args: unknown[]) =>
    selectDeemixDownloadDirectory(...args),
  testDeemixConnection: (...args: unknown[]) =>
    testDeemixConnection(...args),
}));

const connectedAccount = {
  accountName: "Paid account",
  userId: "12345",
  country: "NO",
  canStreamHq: true,
  canStreamLossless: true,
  message: "Connected to Tidal. Lossless streaming is available.",
};

describe("DeemixSettingsPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    resetDeemixAvailabilityForTests();
    getDeemixPublicApiStatus.mockResolvedValue({
      available: true,
      message: null,
      checkedAt: "2026-12-21T00:00:00Z",
    });
    getDeemixCredentialStatus.mockResolvedValue({
      configured: false,
      source: "none",
    });
    saveDeemixArl.mockResolvedValue(connectedAccount);
    selectDeemixDownloadDirectory.mockResolvedValue("D:\\Music\\Incoming");
    testDeemixConnection.mockResolvedValue(connectedAccount);
    deleteDeemixArl.mockResolvedValue({ configured: false, source: "none" });
  });

  it("says when Tidal's public API has closed", async () => {
    getDeemixPublicApiStatus.mockResolvedValue({
      available: false,
      message: "Tidal helper is unavailable, so Tidal can't search or download.",
      checkedAt: "2026-12-21T00:00:00Z",
    });
    render(<DeemixSettingsPanel />);
    expect(
      await screen.findByText(/Tidal helper is unavailable/),
    ).toBeInTheDocument();
  });

  it("starts browser sign-in without collecting secrets", async () => {
    render(<DeemixSettingsPanel />);
    await screen.findByText("Not signed in to Tidal");

    fireEvent.click(screen.getByRole("button", { name: "Sign in to Tidal" }));

    await waitFor(() => expect(saveDeemixArl).toHaveBeenCalledWith(""));
    expect(await screen.findByText("Paid account")).toBeInTheDocument();
    expect(screen.getByText(/Lossless available/)).toBeInTheDocument();
    expect(document.querySelector("input[type=password]")).toBeNull();
  });

  it("tests and removes an existing stored ARL", async () => {
    getDeemixCredentialStatus.mockResolvedValue({
      configured: true,
      source: "windowsCredentialManager",
    });
    render(<DeemixSettingsPanel />);
    await screen.findByText(/Tidal session stored securely/);

    fireEvent.click(screen.getByRole("button", { name: "Test connection" }));
    expect(await screen.findByText("Paid account")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Sign out" }));
    await waitFor(() => expect(deleteDeemixArl).toHaveBeenCalled());
    expect(await screen.findByText("Signed out of Tidal.")).toBeInTheDocument();
  });

  it("selects and clears the future download folder", async () => {
    const onDownloadPathChange = vi.fn().mockResolvedValue(undefined);
    render(
      <DeemixSettingsPanel
        downloadPath={"D:\\Music\\Existing"}
        onDownloadPathChange={onDownloadPathChange}
      />,
    );
    await screen.findByText("Not signed in to Tidal");

    fireEvent.click(screen.getByRole("button", { name: "Browse" }));
    await waitFor(() =>
      expect(selectDeemixDownloadDirectory).toHaveBeenCalledWith(
        "D:\\Music\\Existing",
      ),
    );
    expect(onDownloadPathChange).toHaveBeenCalledWith("D:\\Music\\Incoming");
    expect(
      await screen.findByText("Tidal download folder saved."),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Clear" }));
    await waitFor(() => expect(onDownloadPathChange).toHaveBeenCalledWith(""));
  });

  it("saves FLAC and album-folder organization preferences", async () => {
    const onQualityChange = vi.fn().mockResolvedValue(true);
    const onFallbackChange = vi.fn().mockResolvedValue(true);
    const onOrganizationChange = vi.fn().mockResolvedValue(true);
    render(
      <DeemixSettingsPanel
        quality="mp3_320"
        organization="flat_artist_album_year"
        onQualityChange={onQualityChange}
        onFallbackChange={onFallbackChange}
        onOrganizationChange={onOrganizationChange}
      />,
    );
    await screen.findByText("Not signed in to Tidal");

    fireEvent.change(screen.getByLabelText("AAC fallback"), { target: { value: "strict" } });
    await waitFor(() => expect(onFallbackChange).toHaveBeenCalledWith(false));
    fireEvent.change(screen.getByLabelText("Tidal audio quality"), {
      target: { value: "flac" },
    });
    await waitFor(() => expect(onQualityChange).toHaveBeenCalledWith("flac"));

    fireEvent.change(screen.getByLabelText("Tidal folder organization"), {
      target: { value: "artist_album_year_folders" },
    });
    await waitFor(() =>
      expect(onOrganizationChange).toHaveBeenCalledWith(
        "artist_album_year_folders",
      ),
    );
  });
});
