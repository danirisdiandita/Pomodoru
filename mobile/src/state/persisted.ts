import Storage from "expo-sqlite/kv-store";
import { useSyncExternalStore } from "react";

export type Store<T> = {
  get(): T;
  set(next: T | ((prev: T) => T)): void;
  subscribe(listener: () => void): () => void;
};

/**
 * A value mirrored to the SQLite key-value store. Reads are synchronous so the timer is correct on
 * the first frame after a cold start; `parse` rejects anything an older build or a bug left behind.
 */
export function persistedStore<T>(key: string, parse: (raw: unknown) => T | null, fallback: () => T): Store<T> {
  let value = load();
  const listeners = new Set<() => void>();

  function load(): T {
    const raw = Storage.getItemSync(key);
    if (raw === null) return fallback();
    try {
      return parse(JSON.parse(raw)) ?? fallback();
    } catch {
      return fallback();
    }
  }

  return {
    get: () => value,
    set(next) {
      const resolved = typeof next === "function" ? (next as (prev: T) => T)(value) : next;
      if (Object.is(resolved, value)) return;
      value = resolved;
      Storage.setItemSync(key, JSON.stringify(resolved));
      listeners.forEach((listener) => listener());
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

/** A value that lasts until the app quits. */
export function memoryStore<T>(initial: T): Store<T> {
  let value = initial;
  const listeners = new Set<() => void>();
  return {
    get: () => value,
    set(next) {
      const resolved = typeof next === "function" ? (next as (prev: T) => T)(value) : next;
      if (Object.is(resolved, value)) return;
      value = resolved;
      listeners.forEach((listener) => listener());
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

export function useStore<T>(store: Store<T>): T {
  return useSyncExternalStore(store.subscribe, store.get);
}
