import { WritableSignal, Signal } from "@angular/core";

export function addEntityToSignal<T extends { id: string }>(
  signal: WritableSignal<T[]>,
  entity: T
): void {
  if (!signal().some((e) => e.id === entity.id)) {
    signal.update((items) => [entity, ...items]);
  }
}

export function removeEntityFromSignal<T extends { id: string }>(
  signal: WritableSignal<T[]>,
  id: string
): void {
  signal.update((items) => items.filter((item) => item.id !== id));
}

export function updateEntityInSignal<T extends { id: string }>(
  signal: WritableSignal<T[]>,
  id: string,
  changes: Partial<T>
): void {
  signal.update((items) => items.map((item) => (item.id === id ? { ...item, ...changes } : item)));
}

export function findEntityById<T extends { id: string }>(
  signal: Signal<T[]>,
  id: string
): T | undefined {
  return signal().find((e) => e.id === id);
}

export function mergeEntities<T extends { id: string }>(
  existing: T[],
  newEntities: T[],
  updateExisting = true
): T[] {
  const entityMap = new Map(existing.map((e) => [e.id, e]));

  for (const entity of newEntities) {
    if (updateExisting || !entityMap.has(entity.id)) {
      entityMap.set(
        entity.id,
        updateExisting ? { ...entityMap.get(entity.id), ...entity } : entity
      );
    }
  }

  return Array.from(entityMap.values());
}
