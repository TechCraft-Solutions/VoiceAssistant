import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { GLTFResult } from "@models/three-js.model";
import { inject } from "@angular/core";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

export interface ModelLoadResult {
  model: THREE.Object3D;
  mixer: THREE.AnimationMixer;
  animations: { [key: string]: THREE.AnimationAction };
  idleAction: THREE.AnimationAction;
}

export class ModelLoaderService {
  private logger = getLoggingService();

  async loadModel(
    scene: THREE.Scene,
    path: string,
    onProgress?: (loading: boolean) => void
  ): Promise<ModelLoadResult | null> {
    this.logger.debug(`loadModel: Loading model from ${path}`, { context: "ModelLoaderService" });
    return new Promise((resolve) => {
      const loader = new GLTFLoader();

      loader.load(
        path,
        (gltf: GLTFResult) => {
          this.logger.debug("loadModel: Model loaded successfully", { context: "ModelLoaderService" });
          onProgress?.(false);

          const model = gltf.scene as THREE.Group;
          scene.add(model);

          let mixer: THREE.AnimationMixer | null = null;
          let idleAction: THREE.AnimationAction | null = null;
          const animations: { [key: string]: THREE.AnimationAction } = {};

          if (gltf.animations && gltf.animations.length > 0) {
            mixer = new THREE.AnimationMixer(model);

            gltf.animations.forEach((clip: THREE.AnimationClip) => {
              animations[clip.name.toLowerCase()] = mixer!.clipAction(clip);
            });

            const idleClip = this.findBestIdleAnimation(gltf.animations);
            if (idleClip) {
              idleAction = mixer.clipAction(idleClip);
              idleAction.play();
            } else if (gltf.animations.length > 0) {
              idleAction = mixer.clipAction(gltf.animations[0]);
              idleAction.play();
            }
          } else {
            this.adjustModelPose(model);
          }

          const box = new THREE.Box3().setFromObject(model);
          const center = box.getCenter(new THREE.Vector3());
          const size = box.getSize(new THREE.Vector3());

          model.position.x = -center.x;
          model.position.y = -center.y;
          model.position.z = -center.z;

          const maxDim = Math.max(size.x, size.y, size.z);
          const scale = 6 / maxDim;
          model.scale.set(scale, scale, scale);

          model.position.y = (-size.y * scale) / 2;

          resolve({ model, mixer: mixer!, animations, idleAction: idleAction! });
        },
        undefined,
        (error: unknown) => {
          this.logger.error("loadModel: Error loading model", error, { context: "ModelLoaderService" });
          onProgress?.(false);
          resolve(null);
        }
      );
    });
  }

  private findBestIdleAnimation(
    animations: THREE.AnimationClip[]
  ): THREE.AnimationClip | undefined {
    const idleNames = ["idle", "wait", "standing", "breathing", "default", "base"];

    for (const name of idleNames) {
      const found = animations.find((clip) => clip.name.toLowerCase().includes(name));
      if (found) return found;
    }

    return animations[0];
  }

  private adjustModelPose(model: THREE.Object3D): void {
    model.traverse((child: unknown) => {
      if ((child as THREE.Bone).isBone) {
        const bone = child as THREE.Bone;
        if (
          bone.name.toLowerCase().includes("upperarm") ||
          (bone.name.toLowerCase().includes("arm") &&
            (bone.name.toLowerCase().includes("left") ||
              bone.name.toLowerCase().includes("l") ||
              bone.name.toLowerCase().includes("right") ||
              bone.name.toLowerCase().includes("r")))
        ) {
          if (bone.name.toLowerCase().includes("left")) {
            bone.rotation.z = -Math.PI / 6;
            bone.rotation.x = -Math.PI / 12;
          } else if (bone.name.toLowerCase().includes("right")) {
            bone.rotation.z = Math.PI / 6;
            bone.rotation.x = -Math.PI / 12;
          }
        }
      }
    });
  }
}
