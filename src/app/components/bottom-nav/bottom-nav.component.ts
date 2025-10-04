/* sys lib */
import { Component } from "@angular/core";
import { CommonModule } from "@angular/common";
import { RouterLink } from "@angular/router";

/* materials */
import { MatIconModule } from "@angular/material/icon";

@Component({
  selector: "app-bottom-nav",
  standalone: true,
  imports: [CommonModule, RouterLink, MatIconModule],
  templateUrl: "./bottom-nav.component.html",
})
export class BottomNav {}
