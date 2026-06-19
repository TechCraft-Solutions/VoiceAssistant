/* sys lib */
import { Component, ChangeDetectionStrategy, inject } from "@angular/core";
import { CommonModule } from "@angular/common";
import { RouterLink } from "@angular/router";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */

interface BottomNavItem {
  url: string;
  icon: string;
  label: string;
}

@Component({
  selector: "app-bottom-nav",
  standalone: true,
  imports: [CommonModule, RouterLink, MatIconModule],
  templateUrl: "./bottom-nav.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BottomNavComponent {
  bottomNavItems: BottomNavItem[] = [
    { url: "/home", icon: "home", label: "Home" },
    { url: "/vlm", icon: "image", label: "VLM" },
    { url: "/command", icon: "code", label: "Commands" },
    { url: "/settings", icon: "settings", label: "Settings" },
  ];

  constructor() {}
}
