import { useState } from "react";
import { PhoneIncoming } from "lucide-react";
import type { CallConfig, CallView, AudioDevice } from "../types";
import "./call-detection.css";

const messages: Record<string, [string, string]> = {
  checking: [
    "Erkennung wird geprüft. Vor der Automatik einige Sekunden ohne Anruf warten.",
    "Checking detection. Allow a few seconds without a call before automatic recording.",
  ],
  ready: ["Bereit für den nächsten Anruf.", "Ready for the next call."],
  permission: [
    "Zugriff fehlt. In macOS unter Datenschutz & Sicherheit → Bedienungshilfen erlauben.",
    "Allow access in macOS under Privacy & Security → Accessibility.",
  ],
  unknown: [
    "Anruf nicht eindeutig erkannt. Bei Bedarf manuell starten.",
    "Call not confirmed. Start manually if needed.",
  ],
  dismissed: ["Dieser Anruf wird übersprungen.", "Skipping this call."],
  starting: [
    "Anruf wird vor dem Start erneut geprüft.",
    "Checking the call again before starting.",
  ],
  stopping: [
    "Automatische Aufnahme wird beendet.",
    "Stopping automatic recording.",
  ],
  failed: [
    "Kein Start. Geräte und Berechtigungen prüfen oder manuell starten.",
    "Could not start. Check devices and permissions or start manually.",
  ],
  recording: ["Anruf wird aufgenommen.", "Recording call."],
  prompt: ["Anruf erkannt.", "Call detected."],
};

function sourceText(mic: string | null, de: boolean, devices: AudioDevice[]) {
  const name = devices.find(
    (d) => d.source === "microphone" && d.id === mic,
  )?.name;
  return (
    (de ? "Gesamter Computerton" : "All computer audio") +
    (mic
      ? " + " + (name || (de ? "Mikrofon" : "microphone"))
      : de
        ? " · Mikrofon aus"
        : " · microphone off")
  );
}

export function CallSettings({
  view,
  de,
  devices,
  source,
  blocked,
  configure,
}: {
  view: CallView;
  de: boolean;
  devices: AudioDevice[];
  source: Omit<CallConfig, "mode" | "zoom" | "teams" | "chime" | "confirmed">;
  blocked: boolean;
  configure: (config: CallConfig | null) => void;
}) {
  const [mode, setMode] = useState<"off" | "ask" | "automatic">("off");
  const [zoom, setZoom] = useState(false),
    [teams, setTeams] = useState(false),
    [chime, setChime] = useState(false);
  const [approval, setApproval] = useState("");
  const selected = JSON.stringify([source, zoom, teams, chime]);
  const confirmed = mode === "automatic" && approval === selected;
  const active = view.config;
  const sources = active ?? source;
  const missing =
    !source.modelId ||
    !source.systemDeviceId ||
    source.microphoneDeviceId === "";
  return (
    <div className="call-settings">
      <h3>
        <PhoneIncoming size={17} aria-hidden="true" />
        {de ? "Anrufe erkennen" : "Call detection"}
      </h3>
      {active ? (
        <div className="call-actions">
          <strong>
            {active.mode === "ask"
              ? de
                ? "Vorher fragen"
                : "Ask first"
              : de
                ? "Automatisch aufnehmen"
                : "Record automatically"}{" "}
            ·{" "}
            {[active.zoom && "Zoom", active.teams && "Teams"]
              .filter(Boolean)
              .join(", ")}{" "}
            ·{" "}
            {active.chime
              ? de
                ? "Ton an"
                : "Sound on"
              : de
                ? "Ton aus"
                : "Sound off"}
          </strong>
          <button
            type="button"
            className="secondary"
            disabled={view.automaticRecording}
            onClick={() => {
              setMode("off");
              setApproval("");
              configure(null);
            }}
          >
            {de ? "Erkennung ausschalten" : "Turn detection off"}
          </button>
        </div>
      ) : (
        <label>
          {de ? "Bei einem Anruf" : "When a call starts"}
          <select
            value={mode}
            onChange={(e) => {
              setApproval("");
              setMode(e.target.value as typeof mode);
            }}
          >
            <option value="off">
              {de ? "Manuell · keine Erkennung" : "Manual · detection off"}
            </option>
            <option value="ask">
              {de ? "Einmal pro Anruf fragen" : "Ask once per call"}
            </option>
            <option value="automatic">
              {de ? "Automatisch aufnehmen" : "Record automatically"}
            </option>
          </select>
        </label>
      )}
      {(active || mode !== "off") && (
        <>
          {!active && (
            <div className="call-actions">
              <label>
                <input
                  type="checkbox"
                  checked={zoom}
                  onChange={(e) => {
                    setZoom(e.target.checked);
                    setApproval("");
                  }}
                />
                Zoom
              </label>
              <label>
                <input
                  type="checkbox"
                  checked={teams}
                  onChange={(e) => {
                    setTeams(e.target.checked);
                    setApproval("");
                  }}
                />
                Microsoft Teams
              </label>
              <label>
                <input
                  type="checkbox"
                  checked={chime}
                  onChange={(e) => setChime(e.target.checked)}
                />
                {de ? "Hinweiston" : "Play a sound"}
              </label>
            </div>
          )}
          <p>
            {de
              ? "Nur bis zum Beenden der App. Die Aufnahmequellen bleiben bis zum Ausschalten der Erkennung festgelegt."
              : "Until the app quits. Sources stay fixed until detection is turned off."}
          </p>
          <strong>
            {sourceText(sources.microphoneDeviceId, de, devices)} ·{" "}
            {sources.modelId}
          </strong>
          {(active?.mode ?? mode) === "automatic" ? (
            <p>
              {de
                ? "Start ohne Nachfrage. Bei fehlender Anruferkennung endet die automatische Aufnahme. Vor dem Ausschalten zuerst die Aufnahme beenden."
                : "Starts without asking. Automatic recording ends if detection is lost. Stop recording before turning detection off."}
            </p>
          ) : (
            <p>
              {de
                ? "Erst nach deinem Klick wird aufgenommen. Beende die Aufnahme selbst."
                : "Recording starts only after you click. Stop it manually."}
            </p>
          )}
          {active ? (
            <p role="status">{messages[view.status]?.[de ? 0 : 1]}</p>
          ) : (
            <>
              <p>
                {de
                  ? "Für die Desktop-Apps ist die macOS-Freigabe unter Datenschutz & Sicherheit → Bedienungshilfen nötig. Zustimmung aller Beteiligten einholen."
                  : "Desktop apps require macOS Privacy & Security → Accessibility. Get everyone’s consent."}
              </p>
              {mode === "automatic" && (
                <label>
                  <input
                    type="checkbox"
                    checked={confirmed}
                    onChange={(e) =>
                      setApproval(e.target.checked ? selected : "")
                    }
                  />
                  {de
                    ? "Ich erlaube den automatischen Start mit diesen Apps und Tonquellen."
                    : "I allow automatic recording with these apps and audio sources."}
                </label>
              )}
              {missing && (
                <p>
                  {de
                    ? "Unter Meeting zuerst Modell und Geräte auswählen."
                    : "Choose a model and devices under Meeting first."}
                </p>
              )}
              <button
                type="button"
                className="primary"
                disabled={
                  blocked ||
                  missing ||
                  !(zoom || teams) ||
                  (mode === "automatic" && !confirmed)
                }
                onClick={() => {
                  if (mode !== "off")
                    configure({
                      ...source,
                      mode,
                      zoom,
                      teams,
                      chime,
                      confirmed,
                    });
                }}
              >
                {de ? "Erkennung aktivieren" : "Enable detection"}
              </button>
            </>
          )}
        </>
      )}
    </div>
  );
}

export function CallNotice({
  view,
  de,
  devices,
  blocked,
  answer,
  stop,
  disable,
}: {
  view: CallView;
  de: boolean;
  devices: AudioDevice[];
  blocked: boolean;
  answer: (id: number, start: boolean) => void;
  stop: () => void;
  disable: () => void;
}) {
  const config = view.config;
  if (!config) return null;
  const id = view.prompt;
  const app = view.app === "zoom" ? "Zoom" : "Microsoft Teams";
  const warning = ["unknown", "permission", "failed"].includes(view.status);
  if (
    id === null &&
    !view.automaticRecording &&
    !warning &&
    view.status !== "starting" &&
    config.mode !== "automatic"
  )
    return null;
  return (
    <aside
      className="call-notice notice"
      role={id !== null || warning ? "alert" : "status"}
    >
      <PhoneIncoming size={18} aria-hidden="true" />
      {id !== null ? (
        <>
          <div>
            <strong>
              {app} · {de ? "Aufnahme starten?" : "Start recording?"}
            </strong>
            <p>
              {sourceText(config.microphoneDeviceId, de, devices)} ·{" "}
              {de ? "Manuell beenden" : "Stop manually"}
            </p>
          </div>
          <button
            type="button"
            className="primary"
            disabled={blocked}
            onClick={() => answer(id, true)}
          >
            {de ? "Aufnahme starten" : "Start recording"}
          </button>
          <button
            type="button"
            className="secondary"
            disabled={blocked}
            onClick={() => answer(id, false)}
          >
            {de ? "Überspringen" : "Dismiss"}
          </button>
        </>
      ) : (
        <>
          <span>
            {config.mode === "automatic"
              ? de
                ? "Aufnahmeautomatik"
                : "Auto-record"
              : de
                ? "Anruferkennung"
                : "Call detection"}{" "}
            · {messages[view.status]?.[de ? 0 : 1]}
          </span>
          <button
            type="button"
            className="secondary"
            disabled={blocked}
            onClick={view.automaticRecording ? stop : disable}
          >
            {view.automaticRecording
              ? de
                ? "Aufnahme beenden"
                : "Stop recording"
              : de
                ? "Ausschalten"
                : "Turn off"}
          </button>
        </>
      )}
    </aside>
  );
}
