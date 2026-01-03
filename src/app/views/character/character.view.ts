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

@Component({
  selector: "app-character",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, MatCheckboxModule],
  templateUrl: "./character.view.html",
})
export class CharacterView implements OnInit, OnDestroy {
  isLoading = true;
  isMobile = false;

  private scene: any;
  private camera: any;
  private renderer: any;
  private model: any;
  private mixer: any;
  private animations: any = {};
  private currentAction: any;
  private idleAction: any;
  private currentEmotion = "idle";
  private settingsChangeListener: ((settings: any) => void) | null = null;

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
  ) {}

  async ngOnInit(): Promise<void> {
    await this.checkDeviceType();
    this.initThreeJS();

    await this.loadModel();
    this.setupWindowCloseListener();
    this.setupSettingsListener();
  }

  ngOnDestroy(): void {
    this.cleanup();
    this.removeSettingsListener();
  }

  private async setupWindowCloseListener(): Promise<void> {
    if ((window as any).__TAURI__) {
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      const currentWindow = getCurrentWebviewWindow();

      currentWindow.onCloseRequested(async () => {
        this.cleanup();
      });
    }
  }

  private setupSettingsListener(): void {
    this.settingsChangeListener = (settings: any) => {
      if (settings && settings.currentTheme) {
        this.themeService.setTheme(settings.currentTheme);
      }
    };
    this.settingsService.addSettingsChangeListener(this.settingsChangeListener);
  }

  private removeSettingsListener(): void {
    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
      this.settingsChangeListener = null;
    }
  }

  private initThreeJS(): void {
    this.scene = new THREE.Scene();

    this.scene.background = new THREE.Color(0xf3f4f6);

    this.camera = new THREE.PerspectiveCamera(75, this.getAspectRatio(), 0.1, 1000);
    this.camera.position.set(0, 0, 5);

    this.renderer = new THREE.WebGLRenderer({ antialias: true });
    this.setSize();
    this.renderer.setClearColor(0xf3f4f6);

    const modelContainer = document.getElementById("model-container");
    if (modelContainer) {
      modelContainer.innerHTML = "";
      modelContainer.appendChild(this.renderer.domElement);
    }

    const ambientLight = new THREE.AmbientLight(0xffffff, 0.6);
    this.scene.add(ambientLight);

    const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
    directionalLight.position.set(1, 1, 1);
    this.scene.add(directionalLight);

    window.addEventListener("resize", this.onWindowResize.bind(this), false);

    this.animate();
  }

  private getAspectRatio(): number {
    const modelContainer = document.getElementById("model-container");
    if (modelContainer) {
      return modelContainer.clientWidth / modelContainer.clientHeight;
    }

    return window.innerWidth / window.innerHeight;
  }

  private setSize(): void {
    const modelContainer = document.getElementById("model-container");
    if (modelContainer && this.renderer) {
      this.renderer.setSize(modelContainer.clientWidth, modelContainer.clientHeight);
    }
  }

  private async loadModel(): Promise<void> {
    const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
    const loader = new GLTFLoader();

    loader.load(
      "assets/3d/scene.gltf",
      (gltf: any) => {
        this.isLoading = false;

        this.model = gltf.scene;
        this.scene.add(this.model);

        if (gltf.animations && gltf.animations.length > 0) {
          this.mixer = new THREE.AnimationMixer(this.model);

          gltf.animations.forEach((clip: any) => {
            this.animations[clip.name.toLowerCase()] = this.mixer.clipAction(clip);
          });

          const idleClip = this.findBestIdleAnimation(gltf.animations);
          if (idleClip) {
            this.idleAction = this.mixer.clipAction(idleClip);
            this.currentAction = this.idleAction;
            this.currentAction.play();
          } else if (gltf.animations.length > 0) {
            this.idleAction = this.mixer.clipAction(gltf.animations[0]);
            this.currentAction = this.idleAction;
            this.currentAction.play();
          }
        } else {
          this.adjustModelPose(this.model);
        }

        const box = new THREE.Box3().setFromObject(this.model);
        const center = box.getCenter(new THREE.Vector3());
        const size = box.getSize(new THREE.Vector3());

        this.model.position.x = -center.x;
        this.model.position.y = -center.y;
        this.model.position.z = -center.z;

        const maxDim = Math.max(size.x, size.y, size.z);
        const scale = 6 / maxDim;
        this.model.scale.set(scale, scale, scale);

        this.model.position.y = (-size.y * scale) / 2;
      },
      undefined,
      (error: any) => {
        console.error("Error loading model:", error);

        const loadingElement = document.getElementById("loading");
        if (loadingElement) {
          loadingElement.textContent = "Error loading model: " + error.message;
        }
        this.isLoading = false;
      }
    );
  }

  private findBestIdleAnimation(animations: any[]): any {
    const idleNames = ["idle", "wait", "standing", "breathing", "default", "base"];

    for (const name of idleNames) {
      const found = animations.find((clip) => clip.name.toLowerCase().includes(name));
      if (found) return found;
    }

    return animations[0];
  }

  private adjustModelPose(model: any): void {
    model.traverse((child: any) => {
      if (child.isBone) {
        if (
          child.name.toLowerCase().includes("upperarm") ||
          (child.name.toLowerCase().includes("arm") &&
            (child.name.toLowerCase().includes("left") ||
              child.name.toLowerCase().includes("l") ||
              child.name.toLowerCase().includes("right") ||
              child.name.toLowerCase().includes("r")))
        ) {
          if (child.name.toLowerCase().includes("left")) {
            child.rotation.z = -Math.PI / 6;
            child.rotation.x = -Math.PI / 12;
          } else if (child.name.toLowerCase().includes("right")) {
            child.rotation.z = Math.PI / 6;
            child.rotation.x = -Math.PI / 12;
          }
        }
      }
    });
  }

  private onWindowResize(): void {
    if (this.camera && this.renderer) {
      this.camera.aspect = this.getAspectRatio();
      this.camera.updateProjectionMatrix();
      this.setSize();
    }
  }

  private clock = new THREE.Clock();

  private animate(): void {
    requestAnimationFrame(() => this.animate());

    if (this.mixer) {
      this.mixer.update(this.clock.getDelta());
    }

    if (this.renderer && this.camera && this.scene) {
      this.renderer.render(this.scene, this.camera);
    }
  }

  async setCharacterEmotion(emotion: string): Promise<void> {
    if ((window as any).__TAURI__) {
      try {
        await invoke("setCharacterEmotion", { emotion });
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
    if (this.renderer) {
      this.renderer.dispose();
    }

    if (this.scene) {
      this.scene.traverse((obj: any) => {
        if (obj.isMesh) {
          obj.geometry.dispose();

          if (obj.material) {
            if (Array.isArray(obj.material)) {
              obj.material.forEach((material: any) => material.dispose());
            } else {
              obj.material.dispose();
            }
          }
        }
      });
    }

    window.removeEventListener("resize", this.onWindowResize.bind(this), false);
  }

  private async checkDeviceType(): Promise<void> {
    try {
      const deviceType = await invoke("getDeviceType");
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
