import * as THREE from "three";
import { inject } from "@angular/core";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

export class ThreeSetupService {
  private scene: THREE.Scene;
  private camera: THREE.PerspectiveCamera;
  private renderer: THREE.WebGLRenderer;
  private clock: THREE.Clock;
  private logger = getLoggingService();

  constructor() {
    this.scene = new THREE.Scene();
    this.camera = {} as THREE.PerspectiveCamera;
    this.renderer = {} as THREE.WebGLRenderer;
    this.clock = new THREE.Clock();
    this.logger.debug("ThreeSetupService: Initialized", { context: "ThreeSetupService" });
  }

  getScene(): THREE.Scene {
    return this.scene;
  }

  getCamera(): THREE.PerspectiveCamera {
    return this.camera;
  }

  getRenderer(): THREE.WebGLRenderer {
    return this.renderer;
  }

  getClock(): THREE.Clock {
    return this.clock;
  }

  init(containerId: string): void {
    this.logger.debug(`init: Initializing Three.js scene in ${containerId}`, { context: "ThreeSetupService" });
    this.scene.background = new THREE.Color(0xf3f4f6);

    this.camera = new THREE.PerspectiveCamera(75, this.getAspectRatio(containerId), 0.1, 1000);
    this.camera.position.set(0, 0, 5);

    this.renderer = new THREE.WebGLRenderer({ antialias: true });
    this.setSize(containerId);
    this.renderer.setClearColor(0xf3f4f6);

    const modelContainer = document.getElementById(containerId);
    if (modelContainer) {
      modelContainer.innerHTML = "";
      modelContainer.appendChild(this.renderer.domElement);
    }

    const ambientLight = new THREE.AmbientLight(0xffffff, 0.6);
    this.scene.add(ambientLight);

    const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
    directionalLight.position.set(1, 1, 1);
    this.scene.add(directionalLight);
  }

  getAspectRatio(containerId: string): number {
    const modelContainer = document.getElementById(containerId);
    if (modelContainer) {
      return modelContainer.clientWidth / modelContainer.clientHeight;
    }
    return window.innerWidth / window.innerHeight;
  }

  setSize(containerId: string): void {
    const modelContainer = document.getElementById(containerId);
    if (modelContainer && this.renderer) {
      this.renderer.setSize(modelContainer.clientWidth, modelContainer.clientHeight);
    }
  }

  onWindowResize(containerId: string): void {
    this.logger.debug("onWindowResize: Handling window resize", { context: "ThreeSetupService" });
    if (this.camera && this.renderer) {
      this.camera.aspect = this.getAspectRatio(containerId);
      this.camera.updateProjectionMatrix();
      this.setSize(containerId);
    }
  }

  animate(mixer?: THREE.AnimationMixer): void {
    requestAnimationFrame(() => this.animate(mixer));

    if (mixer) {
      mixer.update(this.clock.getDelta());
    }

    if (this.renderer && this.camera && this.scene) {
      this.renderer.render(this.scene, this.camera);
    }
  }

  dispose(): void {
    this.logger.debug("dispose: Cleaning up Three.js resources", { context: "ThreeSetupService" });
    if (this.renderer) {
      this.renderer.dispose();
    }

    if (this.scene) {
      this.scene.traverse((obj: unknown) => {
        if ((obj as THREE.Mesh).isMesh) {
          const mesh = obj as THREE.Mesh;
          mesh.geometry.dispose();

          if (mesh.material) {
            if (Array.isArray(mesh.material)) {
              mesh.material.forEach((material: THREE.Material) => material.dispose());
            } else {
              mesh.material.dispose();
            }
          }
        }
      });
    }
  }
}
