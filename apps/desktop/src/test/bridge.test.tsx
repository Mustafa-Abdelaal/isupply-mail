import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { useEffect, useState } from 'react';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { mockBridge, type MockBridge } from './bridge';

// A throwaway component that talks to the backend the way real ones will.
function Probe() {
  const [reply, setReply] = useState('');
  const [news, setNews] = useState('');
  useEffect(() => {
    const unlisten = listen<string>('probe-event', (event) => setNews(event.payload));
    return () => void unlisten.then((stop) => stop());
  }, []);
  return (
    <>
      <button onClick={() => void invoke<string>('probe', { name: 'x' }).then(setReply)}>ask</button>
      <output aria-label="reply">{reply}</output>
      <output aria-label="news">{news}</output>
    </>
  );
}

// T02-AC3
describe('mock Tauri bridge', () => {
  let bridge: MockBridge | undefined;
  beforeEach(() => {
    bridge = mockBridge();
  });
  afterEach(() => {
    cleanup();
    bridge?.reset();
  });

  it('t02_ac3 answers a command from a component and records the call', async () => {
    bridge!.handle('probe', (args) => `hello ${String(args.name)}`);
    render(<Probe />);
    fireEvent.click(screen.getByRole('button'));
    await waitFor(() => expect(screen.getByLabelText('reply').textContent).toBe('hello x'));
    expect(bridge!.calls).toEqual([{ cmd: 'probe', args: { name: 'x' } }]);
  });

  it('t02_ac3 delivers a backend event to a component', async () => {
    render(<Probe />);
    await waitFor(async () => {
      await bridge!.emit('probe-event', 'new mail');
      expect(screen.getByLabelText('news').textContent).toBe('new mail');
    });
  });

  it('t02_ac3 stops delivering after unlisten', async () => {
    const seen: unknown[] = [];
    const stop = await listen('probe-event', (event) => seen.push(event.payload));
    await bridge!.emit('probe-event', 1);
    await stop();
    await bridge!.emit('probe-event', 2);
    expect(seen).toEqual([1]);
  });

  it('t02_ac3 rejects with what the handler throws', async () => {
    bridge!.handle('probe', () => {
      throw new Error('backend said no');
    });
    await expect(invoke('probe')).rejects.toThrow('backend said no');
  });

  it('t02_ac3 rejects a command nobody handles, naming it', async () => {
    await expect(invoke('unknown_command')).rejects.toThrow('unknown_command');
  });

  it('t02_ac3 forgets handlers and calls between tests', async () => {
    bridge!.handle('probe', () => 'old');
    await invoke('probe');
    bridge!.reset();
    bridge = mockBridge();
    expect(bridge.calls).toEqual([]);
    await expect(invoke('probe')).rejects.toThrow('probe');
  });
});
