/* sys lib */
import { Component, OnInit, OnDestroy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatCheckboxModule } from "@angular/material/checkbox";

/* three.js */
import * as THREE from "three";

/* services */
import { DebugService } from "@services/debug.service";

/* tauri */
import { invoke } from "@tauri-apps/api/core";

@Component({
  selector: "app-character",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, MatCheckboxModule],
  templateUrl: "./character.view.html",
})
export class CharacterView implements OnInit, OnDestroy {
  isLoading = true;

  // Three.js variables
  private scene: any;
  private camera: any;
  private renderer: any;
  private model: any;
  private mixer: any;
  private animations: any = {}; // Store all available animations
  private currentAction: any; // Currently playing animation
  private idleAction: any; // Default idle animation
  private currentEmotion = "idle"; // Default emotion state

  // Emotion to animation mapping
  private emotionAnimations: { [key: string]: string } = {
    idle: "idle",
    happy: "wave", // or 'happy' if available
    sad: "sad",
    surprised: "surprised",
    angry: "angry",
    thinking: "thinking",
    listening: "listen",
    talking: "talk",
  };

  constructor(
    private debugService: DebugService
  ) {}

  async ngOnInit(): Promise<void> {
    this.initThreeJS();
    // Load the model after initializing Three.js
    await this.loadModel();
    this.setupWindowCloseListener();
  }

  ngOnDestroy(): void {
    this.cleanup();
  }

  private async setupWindowCloseListener(): Promise<void> {
    if ((window as any).__TAURI__) {
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      const currentWindow = getCurrentWebviewWindow();

      // Setup close button functionality
      currentWindow.onCloseRequested(async () => {
        // Handle cleanup before closing
        this.cleanup();
      });
    }
  }

  private initThreeJS(): void {
    // Create scene
    this.scene = new THREE.Scene();
    // Use a light gray background to match the UI theme instead of transparent
    this.scene.background = new THREE.Color(0xf3f4f6); // Tailwind's gray-100

    // Create camera
    this.camera = new THREE.PerspectiveCamera(
      75,
      this.getAspectRatio(),
      0.1,
      1000
    );
    this.camera.position.set(0, 0, 5); // Start with a reasonable distance

    // Create renderer
    this.renderer = new THREE.WebGLRenderer({ antialias: true });
    this.setSize();
    this.renderer.setClearColor(0xf3f4f6); // Set to match scene background

    // Add the renderer to the DOM
    const modelContainer = document.getElementById("model-container");
    if (modelContainer) {
      // Clear any existing content
      modelContainer.innerHTML = '';
      modelContainer.appendChild(this.renderer.domElement);
    }

    // Add lighting
    const ambientLight = new THREE.AmbientLight(0xffffff, 0.6);
    this.scene.add(ambientLight);

    const directionalLight = new THREE.DirectionalLight(0xffffff, 0.8);
    directionalLight.position.set(1, 1, 1);
    this.scene.add(directionalLight);

    // Handle window resize
    window.addEventListener("resize", this.onWindowResize.bind(this), false);

    // Start animation loop
    this.animate();
  }

  private getAspectRatio(): number {
    const modelContainer = document.getElementById("model-container");
    if (modelContainer) {
      return modelContainer.clientWidth / modelContainer.clientHeight;
    }
    // Default aspect ratio if container not available yet
    return window.innerWidth / window.innerHeight;
  }

  private setSize(): void {
    const modelContainer = document.getElementById("model-container");
    if (modelContainer && this.renderer) {
      this.renderer.setSize(modelContainer.clientWidth, modelContainer.clientHeight);
    }
  }

  private async loadModel(): Promise<void> {
    // Dynamically import GLTFLoader
    const { GLTFLoader } = await import('three/examples/jsm/loaders/GLTFLoader.js');
    const loader = new GLTFLoader();

    // Load the 3D model
    loader.load(
      "assets/3d/scene.gltf",
      (gltf: any) => {
        // Remove loading text
        this.isLoading = false;

        // Add model to scene (gltf.scene contains the model)
        this.model = gltf.scene;
        this.scene.add(this.model);

        // Create animation mixer if animations are available
        if (gltf.animations && gltf.animations.length > 0) {
          this.mixer = new THREE.AnimationMixer(this.model);

          // Store all animations
          gltf.animations.forEach((clip: any) => {
            this.animations[clip.name.toLowerCase()] = this.mixer.clipAction(clip);
          });

          // Set up idle animation as default
          const idleClip = this.findBestIdleAnimation(gltf.animations);
          if (idleClip) {
            this.idleAction = this.mixer.clipAction(idleClip);
            this.currentAction = this.idleAction;
            this.currentAction.play();
          } else if (gltf.animations.length > 0) {
            // Fallback to first animation
            this.idleAction = this.mixer.clipAction(gltf.animations[0]);
            this.currentAction = this.idleAction;
            this.currentAction.play();
          }
        } else {
          // If no animations, try to manually adjust T-pose to A-pose (arms down)
          this.adjustModelPose(this.model);
        }

        // Center and scale the model appropriately
        const box = new THREE.Box3().setFromObject(this.model);
        const center = box.getCenter(new THREE.Vector3());
        const size = box.getSize(new THREE.Vector3());

        // Adjust the model's position so it's centered at origin
        this.model.position.x = -center.x;
        this.model.position.y = -center.y;
        this.model.position.z = -center.z;

        // Scale the model to fit properly in the view (increased scale factor)
        const maxDim = Math.max(size.x, size.y, size.z);
        const scale = 6 / maxDim; // Increased scale to 6 units for larger display
        this.model.scale.set(scale, scale, scale);

        // Position the model in front of the camera
        this.model.position.y = (-size.y * scale) / 2; // Position bottom of model at y=0
      },
      undefined,
      (error: any) => {
        console.error("Error loading model:", error);
        // Update loading text to show error
        const loadingElement = document.getElementById("loading");
        if (loadingElement) {
          loadingElement.textContent = "Error loading model: " + error.message;
        }
        this.isLoading = false;
      }
    );
  }

  // Find the best idle animation from available animations
  private findBestIdleAnimation(animations: any[]): any {
    // Look for common idle animation names
    const idleNames = ["idle", "wait", "standing", "breathing", "default", "base"];

    for (const name of idleNames) {
      const found = animations.find((clip) => clip.name.toLowerCase().includes(name));
      if (found) return found;
    }

    // Return first animation if no idle animation found
    return animations[0];
  }

  // Function to adjust model pose if no animations are available
  private adjustModelPose(model: any): void {
    // Look for arm bones and adjust them from T-pose to a more natural position
    // This is a general approach that works with most humanoid models
    model.traverse((child: any) => {
      if (child.isBone) {
        // Adjust upper arm bones
        if (
          child.name.toLowerCase().includes("upperarm") ||
          (child.name.toLowerCase().includes("arm") &&
            (child.name.toLowerCase().includes("left") ||
              child.name.toLowerCase().includes("l") ||
              child.name.toLowerCase().includes("right") ||
              child.name.toLowerCase().includes("r")))
        ) {
          // Adjust rotation to bring arms down from T-pose
          // This is a general adjustment - the exact values might need fine-tuning
          if (child.name.toLowerCase().includes("left")) {
            child.rotation.z = -Math.PI / 6; // Left arm down and slightly forward
            child.rotation.x = -Math.PI / 12;
          } else if (child.name.toLowerCase().includes("right")) {
            child.rotation.z = Math.PI / 6; // Right arm down and slightly forward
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

  // Animation clock for mixer
  private clock = new THREE.Clock();

  private animate(): void {
    requestAnimationFrame(() => this.animate());

    // Update animations if available
    if (this.mixer) {
      this.mixer.update(this.clock.getDelta());
    }

    if (this.renderer && this.camera && this.scene) {
      this.renderer.render(this.scene, this.camera);
    }
  }

  // Function to change animation based on emotion through Tauri API
  async setCharacterEmotion(emotion: string): Promise<void> {
    if ((window as any).__TAURI__) {
      // Call the Tauri command to set emotion
      try {
        await invoke('setCharacterEmotion', { emotion });
      } catch (error) {
        console.error('Error setting character emotion via Tauri:', error);
        // Fallback to local animation if Tauri call fails
        this.setCharacterEmotionLocal(emotion);
      }
    } else {
      // For development/testing in browser, use local animation
      this.setCharacterEmotionLocal(emotion);
    }
  }

  // Local implementation of character emotion setting
  private setCharacterEmotionLocal(emotion: string): void {
    if (!this.mixer || !this.animations) return;

    this.currentEmotion = emotion;
    const emotionKey = emotion.toLowerCase();

    // Look for animation that matches the emotion
    let targetAnimation = null;
    let animationName = "";

    // Try to find exact match first
    for (const [key, value] of Object.entries(this.animations)) {
      if (key.includes(emotionKey) || emotionKey.includes(key)) {
        targetAnimation = value;
        animationName = key;
        break;
      }
    }

    // If no exact match, try general emotion animations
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

    // If still no match, use idle as fallback
    if (!targetAnimation) {
      targetAnimation = this.idleAction;
      animationName = "idle";
    }

    // Cross fade to new animation if different from current
    if (this.currentAction !== targetAnimation) {
      this.currentAction = targetAnimation;
      this.currentAction.reset();
      this.currentAction.play();
    }

    // Return to idle after showing emotion
    this.returnToIdle();
  }

  // Function to return to idle animation after some time
  private async returnToIdle(): Promise<void> {
    if (this.currentEmotion !== "idle") {
      setTimeout(async () => {
        await this.setCharacterEmotion("idle");
      }, 3000); // Return to idle after 3 seconds
    }
  }

  async reloadModel(): Promise<void> {
    // Simply reload the model by calling loadModel again
    // In a real implementation, you might want to dispose of the current model first
    this.isLoading = true;
    // Reinitialize Three.js scene
    this.cleanup();
    this.initThreeJS();
    await this.loadModel();
  }

  // Cleanup function to dispose of Three.js resources
  private cleanup(): void {
    // Dispose of Three.js objects to prevent memory leaks
    if (this.renderer) {
      this.renderer.dispose();
    }

    if (this.scene) {
      // Dispose of geometries and materials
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

    // Remove event listeners
    window.removeEventListener("resize", this.onWindowResize.bind(this), false);
  }
}
