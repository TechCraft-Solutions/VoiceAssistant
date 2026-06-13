import { Component, inject } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatDialogModule, MatDialogRef, MAT_DIALOG_DATA } from "@angular/material/dialog";
import { MatButtonModule } from "@angular/material/button";
import { MatIconModule } from "@angular/material/icon";

export interface ConfirmDialogData {
  message: string;
}

@Component({
  selector: "app-confirm-dialog",
  standalone: true,
  imports: [CommonModule, MatDialogModule, MatButtonModule, MatIconModule],
  template: `
    <div class="p-6 bg-white dark:bg-gray-700 rounded-lg shadow-lg">
      <div class="flex items-center mb-4">
        <mat-icon class="text-red-500 mr-3">warning</mat-icon>
        <h2 class="text-xl font-bold text-gray-900 dark:text-white">Confirm Delete</h2>
      </div>
      <p class="text-gray-600 dark:text-gray-300 mb-6">{{ data.message }}</p>
      <div class="flex justify-end space-x-3">
        <button
          (click)="onCancel()"
          class="px-4 py-2 rounded-lg bg-gray-300 hover:bg-gray-400 text-gray-800 dark:bg-gray-600 dark:hover:bg-gray-500 dark:text-white shadow-md transition-all"
        >
          Cancel
        </button>
        <button
          (click)="onConfirm()"
          class="px-4 py-2 rounded-lg bg-red-600 hover:bg-red-700 text-white shadow-md transition-all"
        >
          Delete
        </button>
      </div>
    </div>
  `,
})
export class ConfirmDialogComponent {
  private dialogRef = inject(MatDialogRef<ConfirmDialogComponent>);
  data: ConfirmDialogData = inject(MAT_DIALOG_DATA);

  onCancel(): void {
    this.dialogRef.close(false);
  }

  onConfirm(): void {
    this.dialogRef.close(true);
  }
}
