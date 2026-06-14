/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectionStrategy, inject } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";
import { Router } from "@angular/router";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatCheckboxModule } from "@angular/material/checkbox";

/* three.js */
import * as THREE from "three";

/* services */
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";
import { TauriApiService } from "@app/api/tauri-api.service";

import { ThreeSetupService } from "./three-setup.service";

/* components */
import { ButtonComponent } from "@components/ui/button/button.component";
import { ModelLoaderService } from "./model-loader.service";

/* utils */
import { IDLE_TIMEOUT_MS } from "@shared/utils/constants";

@Component({
  selector: "app-character",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, MatCheckboxModule, ButtonComponent],
  templateUrl: "./character.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CharacterView implements OnInit, OnDestroy {
  isLoading = true;
  isMobile = false;

  private settingsChangeListener: ((settings: unknown) => void) | null = null;
  private windowCloseHandler: (() => Promise<void>) | null = null;

  private threeSetup: ThreeSetupService;
  private modelLoader: ModelLoaderService;
  private model: unknown;
  private mixer: unknown;
  private animations: Record<string, unknown> = {};
  private currentAction: unknown;
  private idleAction: unknown;
  private currentEmotion = "idle";
  private onWindowResizeBind: () => void;
  private animationFrameId: number | null = null;
  private logger = getLoggingService();
  private tauriApi = inject(TauriApiService);

  private emotionAnimations: { [key: string]: string } = {
    idle: "idle",
    happy: "wave",
    sad: "sad",
    surprised: "surprised",
    angry: "angry",
    thinking: "thinking",
    listening: "listen",
    talking: "talk",
  };

  constructor(
    private router: Router,
    private themeService: ThemeService,
    private settingsService: SettingsService
  ) {
    this.threeSetup = new ThreeSetupService();
    this.modelLoader = new ModelLoaderService();
    this.onWindowResizeBind = this.onWindowResize.bind(this);
  }

  async ngOnInit(): Promise<void> {
    await this.checkDeviceType();
    this.initThreeJS();

    await this.loadModel();
    await this.setupWindowCloseListener(() => this.cleanup());
    this.setupSettingsListener(this.settingsService, this.themeService);
  }

  ngOnDestroy(): void {
    this.cleanup();
    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
    }
  }

  private setupSettingsListener(
    settingsService: SettingsService,
    themeService: ThemeService
  ): void {
    this.settingsChangeListener = (settings: unknown) => {
      if (settings && (settings as Record<string, unknown>)["current_theme"]) {
        themeService.setTheme(
          (settings as Record<string, unknown>)["current_theme"] as "light" | "dark"
        );
      }
    };
    settingsService.addSettingsChangeListener(this.settingsChangeListener);
  }

  private async setupWindowCloseListener(onClose: () => Promise<void> | void): Promise<void> {
    if ((window as unknown as { __TAURI__?: object }).__TAURI__) {
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      const currentWindow = getCurrentWebviewWindow();

      this.windowCloseHandler = async () => {
        await onClose();
      };

      currentWindow.onCloseRequested(async (event) => {
        event.preventDefault();
        await this.windowCloseHandler?.();
      });
    }
  }

  private initThreeJS(): void {
    this.threeSetup.init("model-container");
    this.threeSetup.animate();
    window.addEventListener("resize", this.onWindowResizeBind, false);
  }

  private onWindowResize(): void {
    this.threeSetup.onWindowResize("model-container");
  }

  private async loadModel(): Promise<void> {
    const scene = this.threeSetup.getScene();
    const result = await this.modelLoader.loadModel(scene, "assets/3d/scene.gltf", (loading) => {
      this.isLoading = loading;
    });

    if (result) {
      this.isLoading = false;
      this.model = result.model;
      this.mixer = result.mixer;
      this.animations = result.animations;
      this.idleAction = result.idleAction;
      this.currentAction = result.idleAction;
    }
  }

  private clock = new THREE.Clock();

  private animate(): void {
    this.animationFrameId = requestAnimationFrame(() => this.animate());

    if (this.mixer) {
      (this.mixer as { update: (delta: number) => void }).update(this.clock.getDelta());
    }

    const renderer = this.threeSetup.getRenderer();
    const camera = this.threeSetup.getCamera();
    const scene = this.threeSetup.getScene();

    if (renderer && camera && scene) {
      renderer.render(scene, camera);
    }
  }

  async setCharacterEmotion(emotion: string): Promise<void> {
    if ((window as unknown as { __TAURI__?: object }).__TAURI__) {
      try {
        await this.tauriApi.invoke("set_character_emotion", { emotion });
      } catch (error) {
        this.logger.error("Failed to set character emotion via Tauri", error, { context: "CharacterView" });

        this.setCharacterEmotionLocal(emotion);
      }
    } else {
      this.setCharacterEmotionLocal(emotion);
    }
  }

  private setCharacterEmotionLocal(emotion: string): void {
    if (!this.mixer || !this.animations) return;

    this.currentEmotion = emotion;
    const emotionKey = emotion.toLowerCase();

    let targetAnimation: unknown = null;
    let animationName = "";

    for (const [key, value] of Object.entries(this.animations)) {
      if (key.includes(emotionKey) || emotionKey.includes(key)) {
        targetAnimation = value;
        animationName = key;
        break;
      }
    }

    if (!targetAnimation && this.emotionAnimations[emotionKey]) {
      const targetEmotion = this.emotionAnimations[emotionKey];
      for (const [key, value] of Object.entries(this.animations)) {
        if (key.includes(targetEmotion) || targetEmotion.includes(key)) {
          targetAnimation = value;
          animationName = key;
          break;
        }
      }
    }

    if (!targetAnimation) {
      targetAnimation = this.idleAction;
      animationName = "idle";
    }

    if (this.currentAction !== targetAnimation) {
      this.currentAction = targetAnimation;
      (this.currentAction as { reset: () => void }).reset();
      (this.currentAction as { play: () => void }).play();
    }

    this.returnToIdle();
  }

  private async returnToIdle(): Promise<void> {
    if (this.currentEmotion !== "idle") {
      setTimeout(async () => {
        await this.setCharacterEmotion("idle");
      }, IDLE_TIMEOUT_MS);
    }
  }

  async reloadModel(): Promise<void> {
    this.isLoading = true;

    this.cleanup();
    this.initThreeJS();
    await this.loadModel();
  }

  private cleanup(): void {
    if (this.animationFrameId !== null) {
      cancelAnimationFrame(this.animationFrameId);
      this.animationFrameId = null;
    }
    this.threeSetup.dispose();
    window.removeEventListener("resize", this.onWindowResizeBind, false);
  }

  private async checkDeviceType(): Promise<void> {
    try {
      const deviceType = await this.tauriApi.invoke("get_device_type");
      this.isMobile = deviceType === "mobile";
    } catch (error) {
      this.logger.error("Failed to get device type", error, { context: "CharacterView" });
      this.isMobile = false;
    }
  }

  onBack(): void {
    this.router.navigate(["/"]);
  }
}
