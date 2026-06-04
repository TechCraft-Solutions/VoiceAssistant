import { Injectable } from "@angular/core";

@Injectable({ providedIn: "root" })
export class LogFilterService {
  private filters: Record<string, boolean> = {
    error: true,
    warn: true,
    info: true,
    debug: false,
  };

  isLogVisible(level: string): boolean {
    const filterLevel = level.toLowerCase();
    return this.filters[filterLevel] ?? true;
  }

  toggleFilter(level: string): void {
    const filterLevel = level.toLowerCase();
    if (filterLevel in this.filters) {
      this.filters[filterLevel] = !this.filters[filterLevel];
    }
  }

  setFilter(level: string, enabled: boolean): void {
    this.filters[level.toLowerCase()] = enabled;
  }

  getFilters(): Record<string, boolean> {
    return { ...this.filters };
  }
}
