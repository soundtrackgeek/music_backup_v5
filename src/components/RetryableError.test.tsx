import { fireEvent, render, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { RetryableError } from "./RetryableError";

it("shows the failure with a Retry button, and nothing without a failure", () => {
  const onRetry = vi.fn();
  const { rerender } = render(<RetryableError message="Catalog connections are busy" onRetry={onRetry} />);
  expect(screen.getByRole("alert")).toHaveTextContent("Catalog connections are busy");
  fireEvent.click(screen.getByRole("button", { name: "Retry" }));
  expect(onRetry).toHaveBeenCalledOnce();
  rerender(<RetryableError message={null} onRetry={onRetry} />);
  expect(screen.queryByRole("alert")).toBeNull();
});
