/* sys lib */
import { Component, OnInit, OnDestroy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";
import { Router } from "@angular/router";
import { invoke } from "@tauri-apps/api/core";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatCheckboxModule } from "@angular/material/checkbox";

/* three.js */
import * as THREE from "three";

/* services */
import { DebugService } from "@services/debug.service";
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";

import { ThreeSetupService } from "./three-setup.service";
import { ModelLoaderService } from "./model-loader.service";

/* mixins */
import { SettingsListenerMixin } from "@mixins/settings-listener.mixin";
import { WindowCloseListenerMixin } from "@mixins/window-close-listener.mixin";

@Component({
  selector: "app-character",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, MatCheckboxModule],
  templateUrl: "./character.view.html",
})
export class CharacterView
  extends SettingsListenerMixin(WindowCloseListenerMixin(Object))
  implements OnInit, OnDestroy
{
  isLoading = true;
  isMobile = false;

  private threeSetup: ThreeSetupService;
  private modelLoader: ModelLoaderService;
  private model: any;
  private mixer: any;
  private animations: any = {};
  private currentAction: any;
  private idleAction: any;
  private currentEmotion = "idle";
  private onWindowResizeBind: () => void;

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
    private debugService: DebugService,
    private router: Router,
    private themeService: ThemeService,
    private settingsService: SettingsService
  ) {
    super();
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
    this.cleanupSettingsListener(this.settingsService);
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
    requestAnimationFrame(() => this.animate());

    if (this.mixer) {
      this.mixer.update(this.clock.getDelta());
    }

    const renderer = this.threeSetup.getRenderer();
    const camera = this.threeSetup.getCamera();
    const scene = this.threeSetup.getScene();

    if (renderer && camera && scene) {
      renderer.render(scene, camera);
    }
  }

  async setCharacterEmotion(emotion: string): Promise<void> {
    if ((window as any).__TAURI__) {
      try {
        await invoke("set_character_emotion", { emotion });
      } catch (error) {
        console.error("Error setting character emotion via Tauri:", error);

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

    let targetAnimation = null;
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
      this.currentAction.reset();
      this.currentAction.play();
    }

    this.returnToIdle();
  }

  private async returnToIdle(): Promise<void> {
    if (this.currentEmotion !== "idle") {
      setTimeout(async () => {
        await this.setCharacterEmotion("idle");
      }, 3000);
    }
  }

  async reloadModel(): Promise<void> {
    this.isLoading = true;

    this.cleanup();
    this.initThreeJS();
    await this.loadModel();
  }

  private cleanup(): void {
    this.threeSetup.dispose();
    window.removeEventListener("resize", this.onWindowResizeBind, false);
  }

  private async checkDeviceType(): Promise<void> {
    try {
      const deviceType = await invoke("get_device_type");
      this.isMobile = deviceType === "mobile";
    } catch (error) {
      console.error("Failed to get device type:", error);
      this.isMobile = false;
    }
  }

  onBack(): void {
    this.router.navigate(["/"]);
  }
}
