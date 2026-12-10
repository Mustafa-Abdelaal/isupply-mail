/** Mock of the Tauri command and event bridge, for component and browser tests. Never in a release build. */
import { emit } from '@tauri-apps/api/event';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';

export interface BridgeCall {
  cmd: string;
  args: Record<string, unknown>;
}

export interface MockBridge {
  /** Answers `invoke(cmd, args)`; a thrown value rejects the call. */
  handle(cmd: string, handler: (args: Record<string, unknown>) => unknown): void;
  /** Delivers a backend event to every `listen(event, ...)` subscriber. */
  emit(event: string, payload: unknown): Promise<void>;
  /** The commands invoked so far, without the bridge's own event plumbing. */
  readonly calls: BridgeCall[];
  /** Removes the mock, its handlers, listeners and recorded calls. */
  reset(): void;
}

export function mockBridge(): MockBridge {
  const handlers = new Map<string, (args: Record<string, unknown>) => unknown>();
  const calls: BridgeCall[] = [];

  mockIPC(
    (cmd, payload) => {
      const args = (payload ?? {}) as Record<string, unknown>;
      calls.push({ cmd, args });
      const handler = handlers.get(cmd);
      if (!handler) throw new Error(`no mock handler for command "${cmd}"`);
      return handler(args);
    },
    { shouldMockEvents: true },
  );

  return {
    handle: (cmd, handler) => void handlers.set(cmd, handler),
    emit,
    calls,
    reset() {
      handlers.clear();
      calls.length = 0;
      clearMocks();
      // A component unmounted just before the reset still unlistens a tick later; let that pass.
      mockIPC(
        (cmd) => {
          if (!cmd.startsWith('plugin:event|')) throw new Error(`mock bridge was reset: "${cmd}"`);
        },
        { shouldMockEvents: true },
      );
    },
  };
}
