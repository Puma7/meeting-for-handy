import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CallSettings, CallNotice } from "./CallDetection";
import type { CallView, CallConfig } from "../types";

const source = {
  modelId: "test-model",
  systemDeviceId: "default",
  microphoneDeviceId: null,
};
const config: CallConfig = {
  ...source,
  zoom: true,
  teams: false,
  mode: "ask",
  chime: false,
  confirmed: false,
};
const view: CallView = {
  config: null,
  prompt: null,
  status: "",
  app: null,
  automaticRecording: false,
};
const choose = (value: string) =>
  fireEvent.change(screen.getByRole("combobox"), { target: { value } });
const click = (label: string) => fireEvent.click(screen.getByText(label));
describe("macOS call detection", () => {
  it("keeps manual silent by default and offers a separate chime", () => {
    const configure = vi.fn();
    render(
      <CallSettings
        configure={configure}
        view={view}
        de
        devices={[]}
        blocked={false}
        source={source}
      />,
    );
    expect((screen.getByRole("combobox") as HTMLSelectElement).value).toBe(
      "off",
    );
    expect(screen.queryByText("Erkennung aktivieren")).toBeNull();
    choose("ask");
    click("Erkennung aktivieren");
    expect(configure).not.toHaveBeenCalled();
    click("Zoom");
    click("Hinweiston");
    click("Erkennung aktivieren");
    expect(configure).toHaveBeenCalledWith({ ...config, chime: true });
  });
  it("requires a fresh automatic approval after changing the app or audio", () => {
    const configure = vi.fn();
    const props = {
      configure,
      view,
      de: false,
      devices: [],
      blocked: false,
      source,
    };
    const { rerender } = render(<CallSettings {...props} />);
    choose("automatic");
    click("Zoom");
    click("Enable detection");
    expect(configure).not.toHaveBeenCalled();
    const approve = () =>
      fireEvent.click(screen.getByLabelText(/I allow automatic/));
    approve();
    click("Microsoft Teams");
    click("Enable detection");
    expect(configure).not.toHaveBeenCalled();
    approve();
    rerender(
      <CallSettings
        {...props}
        source={{ ...source, microphoneDeviceId: "mic" }}
      />,
    );
    click("Enable detection");
    expect(configure).not.toHaveBeenCalled();
    approve();
    click("Enable detection");
    expect(configure).toHaveBeenCalledWith({
      ...config,
      microphoneDeviceId: "mic",
      teams: true,
      mode: "automatic",
      confirmed: true,
    });
  });
  it("answers only the current native prompt and never grants capture on render", () => {
    const answer = vi.fn(),
      stop = vi.fn(),
      disable = vi.fn();
    const props = {
      de: false,
      devices: [],
      answer,
      stop,
      disable,
      blocked: false,
    };
    const { rerender } = render(
      <CallNotice
        {...props}
        view={{ ...view, config, prompt: 7, app: "zoom" }}
      />,
    );
    expect(answer).not.toHaveBeenCalled();
    expect(
      screen.getByText(/All computer audio · microphone off/),
    ).toBeTruthy();
    click("Dismiss");
    expect(answer).toHaveBeenCalledWith(7, false);
    rerender(
      <CallNotice
        {...props}
        view={{ ...view, config, prompt: 9, app: "zoom" }}
      />,
    );
    click("Start recording");
    expect(answer).toHaveBeenCalledWith(9, true);
    rerender(
      <CallNotice
        {...props}
        view={{
          ...view,
          config: { ...config, mode: "automatic", confirmed: true },
          automaticRecording: true,
          status: "recording",
        }}
      />,
    );
    click("Stop recording");
    expect(stop).toHaveBeenCalledOnce();
    expect(disable).not.toHaveBeenCalled();
  });
});
