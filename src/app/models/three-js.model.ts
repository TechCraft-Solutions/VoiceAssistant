import * as THREE from "three";

export interface ThreeJSMaterial {
  dispose(): void;
}

export interface GLTFResult {
  scene: THREE.Group;
  animations: THREE.AnimationClip[];
}
