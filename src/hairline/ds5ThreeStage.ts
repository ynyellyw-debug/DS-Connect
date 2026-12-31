import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { DecalGeometry } from "three/examples/jsm/geometries/DecalGeometry.js";
import { decodeDs5Buttons } from "../ds5Buttons";

/**
 * DualSense CFI-ZCT1W 3D mesh adapted from Taohid Animation's CC-BY-4.0 model
 * with named interactive sub-assemblies (sticks, triggers, bumpers, touchpad).
 */

export type DS5Zone =
  | "none"
  | "l2"
  | "r2"
  | "l1"
  | "r1"
  | "l-stick"
  | "r-aim"
  | "touchpad"
  | "dpad"
  | "buttons";

export type CameraPresetId = "hero" | "front" | "top" | "rear";

export interface CameraPreset {
  id: CameraPresetId;
  label: string;
  position: [number, number, number];
  target: [number, number, number];
}

export const CAMERA_PRESETS: CameraPreset[] = [
  { id: "hero", label: "3/4", position: [-2.4, 1.55, 7.55], target: [0, -0.08, 0] },
  { id: "front", label: "Front", position: [0, 0.28, 7.95], target: [0, -0.08, 0] },
  { id: "top", label: "Top", position: [0, 7.6, 2.7], target: [0, 0.05, 0] },
  { id: "rear", label: "Rear", position: [-2.6, 0.35, -8.45], target: [0, -0.15, 0] },
];

export interface DS5ThemeLook {
  isLight: boolean;
  accentHex: string;
  iceHex: string;
}

export function readDS5ThemeLook(el: Element): DS5ThemeLook {
  const cs = getComputedStyle(el);
  const well = cs.getPropertyValue("--well").trim() || "#111318";
  const panel = cs.getPropertyValue("--panel").trim() || "#171a22";
  const coral = cs.getPropertyValue("--coral").trim() || "#fc575e";
  const ice = cs.getPropertyValue("--ice").trim() || "#38bdf8";

  const src = well.startsWith("#") ? well : panel.startsWith("#") ? panel : "#111318";
  const c = new THREE.Color(src);
  const lum = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;

  return {
    isLight: lum > 0.42,
    accentHex: coral.startsWith("#") ? coral : "#fc575e",
    iceHex: ice.startsWith("#") ? ice : "#38bdf8",
  };
}

function mapControlToZone(controlId: string | null | undefined): DS5Zone {
  if (!controlId) return "none";
  if (controlId === "left-stick") return "l-stick";
  if (controlId === "right-stick") return "r-aim";
  if (controlId === "l1") return "l1";
  if (controlId === "r1") return "r1";
  if (controlId === "l2") return "l2";
  if (controlId === "r2") return "r2";
  if (controlId === "touchpad") return "touchpad";
  if (["up", "down", "left", "right"].includes(controlId)) return "dpad";
  if (["triangle", "circle", "cross", "square"].includes(controlId)) return "buttons";
  return "none";
}

function createSymbolDecal(id: string, cap: THREE.Mesh, group: THREE.Group, symbolMats: THREE.MeshStandardMaterial[]) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 256;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  ctx.strokeStyle = "#ffffff";
  ctx.fillStyle = "#ffffff";
  ctx.lineWidth = 20;
  ctx.lineJoin = "round";
  ctx.lineCap = "round";
  ctx.beginPath();

  if (id === "triangle") {
    ctx.moveTo(128, 35);
    ctx.lineTo(230, 213);
    ctx.lineTo(26, 213);
    ctx.closePath();
    ctx.stroke();
  } else if (id === "circle") {
    ctx.arc(128, 128, 92, 0, Math.PI * 2);
    ctx.stroke();
  } else if (id === "square") {
    ctx.strokeRect(43, 43, 170, 170);
  } else if (id === "cross") {
    ctx.moveTo(48, 48);
    ctx.lineTo(208, 208);
    ctx.moveTo(208, 48);
    ctx.lineTo(48, 208);
    ctx.stroke();
  } else {
    const rotMap: Record<string, number> = {
      up: 0,
      right: Math.PI / 2,
      down: Math.PI,
      left: -Math.PI / 2,
    };
    ctx.translate(128, 128);
    ctx.rotate(rotMap[id] ?? 0);
    ctx.moveTo(0, -62);
    ctx.lineTo(65, 40);
    ctx.lineTo(-65, 40);
    ctx.closePath();
    ctx.fill();
  }

  const texture = new THREE.CanvasTexture(canvas);
  texture.anisotropy = 4;
  const mat = new THREE.MeshStandardMaterial({
    color: "#8b94a8",
    map: texture,
    transparent: true,
    depthWrite: false,
    roughness: 0.52,
    polygonOffset: true,
    polygonOffsetFactor: -4,
  });
  symbolMats.push(mat);

  cap.updateWorldMatrix(true, false);
  cap.geometry.computeBoundingBox();
  const bounds = cap.geometry.boundingBox;
  if (!bounds) return;
  const center = bounds.getCenter(new THREE.Vector3());
  center.z = bounds.max.z;
  const isArrow = ["up", "down", "left", "right"].includes(id);
  if (isArrow) {
    if (id === "left") center.x -= 0.045;
    if (id === "right") center.x += 0.045;
    if (id === "up") center.y += 0.045;
    if (id === "down") center.y -= 0.045;
  }
  cap.localToWorld(center);

  const size = isArrow ? 0.11 : 0.235;
  const orientation = new THREE.Euler().setFromQuaternion(cap.getWorldQuaternion(new THREE.Quaternion()));
  const decal = new THREE.Mesh(new DecalGeometry(cap, center, orientation, new THREE.Vector3(size, size, 0.3)), mat);
  decal.geometry.applyMatrix4(group.matrixWorld.clone().invert());
  decal.userData.control = id;
  decal.name = `${id}-symbol`;
  group.add(decal);
}

export interface DualSenseStageCallbacks {
  onLoaded?: () => void;
  onError?: (err: unknown) => void;
  onHoverZone?: (zone: DS5Zone) => void;
  onClickZone?: (zone: DS5Zone) => void;
  onOrbitChange?: (yawDeg: number, pitchDeg: number) => void;
}

export interface DualSenseLiveInput {
  lx: number;
  ly: number;
  rx: number;
  ry: number;
  l2: number;
  r2: number;
  l1: boolean;
  r1: boolean;
  rawButtons: number;
  rawSpecial: number;
}

export class DualSenseStage {
  private canvas: HTMLCanvasElement;
  private container: HTMLElement;
  private renderer: THREE.WebGLRenderer;
  private scene: THREE.Scene;
  private camera: THREE.PerspectiveCamera;
  private orbit: OrbitControls;
  private envTex: THREE.Texture;
  private modelGroup = new THREE.Group();

  private controls = new Map<string, THREE.Group>();
  private shellMaterials: THREE.MeshStandardMaterial[] = [];
  private buttonMaterials: THREE.MeshStandardMaterial[] = [];
  private symbolMaterials: THREE.MeshStandardMaterial[] = [];
  private lightMaterials: THREE.MeshStandardMaterial[] = [];

  private callbacks: DualSenseStageCallbacks;
  private raycaster = new THREE.Raycaster();
  private cursorNdc = new THREE.Vector2();
  private hoverZone: DS5Zone = "none";
  private look: DS5ThemeLook;
  private overrideRgb: [number, number, number] | null = null;
  private liveInput: DualSenseLiveInput = { lx: 0, ly: 0, rx: 0, ry: 0, l2: 0, r2: 0, l1: false, r1: false, rawButtons: 0x0008, rawSpecial: 0 };

  private camTween: {
    targetPos: THREE.Vector3;
    targetLook: THREE.Vector3;
    active: boolean;
  } = {
    targetPos: new THREE.Vector3(...CAMERA_PRESETS[0].position),
    targetLook: new THREE.Vector3(...CAMERA_PRESETS[0].target),
    active: false,
  };

  private ptrDownPos: { x: number; y: number } | null = null;
  private dragging = false;
  private dirty = true;
  private ready = false;
  private shadowPlane: THREE.Mesh;
  private disposed = false;
  private rafId = 0;
  private inAnimate = false;
  private prevTime = 0;
  private resizeObs: ResizeObserver;

  constructor(
    container: HTMLElement,
    canvas: HTMLCanvasElement,
    initialLook: DS5ThemeLook,
    callbacks: DualSenseStageCallbacks
  ) {
    this.container = container;
    this.canvas = canvas;
    this.look = initialLook;
    this.callbacks = callbacks;

    this.renderer = new THREE.WebGLRenderer({
      canvas,
      alpha: true,
      antialias: true,
      powerPreference: "high-performance",
    });
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    this.renderer.outputColorSpace = THREE.SRGBColorSpace;
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.08;
    this.renderer.shadowMap.enabled = true;
    this.renderer.shadowMap.type = THREE.PCFSoftShadowMap;

    this.scene = new THREE.Scene();
    this.scene.add(this.modelGroup);

    const rect = container.getBoundingClientRect();
    const aspect = Math.max(0.5, rect.width / Math.max(1, rect.height));
    this.camera = new THREE.PerspectiveCamera(32, aspect, 0.1, 40);
    this.camera.position.set(...CAMERA_PRESETS[0].position);

    const room = new RoomEnvironment();
    const pmrem = new THREE.PMREMGenerator(this.renderer);
    this.envTex = pmrem.fromScene(room, 0.035).texture;
    this.scene.environment = this.envTex;
    this.scene.environmentIntensity = 0.72;
    room.dispose();
    pmrem.dispose();

    // Studio key + fill + cool Battle-Beaver-inspired rim lighting
    this.scene.add(new THREE.HemisphereLight(0xf2f5ff, 0x1d202a, 0.65));

    const keyLight = new THREE.DirectionalLight(0xfff9f2, 2.45);
    keyLight.position.set(-2.6, 5.2, 5.8);
    keyLight.castShadow = true;
    keyLight.shadow.mapSize.set(512, 512);
    keyLight.shadow.bias = -0.0002;
    keyLight.shadow.normalBias = 0.012;
    this.scene.add(keyLight);

    const fillLight = new THREE.DirectionalLight(0xd7e1ff, 0.85);
    fillLight.position.set(4.8, 0.6, 4.0);
    this.scene.add(fillLight);

    const rimLight = new THREE.DirectionalLight(0xbfd4ff, 2.35);
    rimLight.position.set(0.8, 4.2, -4.4);
    this.scene.add(rimLight);

    // Subtle soft ground reflection shadow ellipse under controller
    const shadowTexCanvas = document.createElement("canvas");
    shadowTexCanvas.width = shadowTexCanvas.height = 128;
    const sctx = shadowTexCanvas.getContext("2d");
    if (sctx) {
      const grad = sctx.createRadialGradient(64, 64, 4, 64, 64, 62);
      grad.addColorStop(0, "rgba(0,0,0,0.42)");
      grad.addColorStop(1, "rgba(0,0,0,0)");
      sctx.fillStyle = grad;
      sctx.fillRect(0, 0, 128, 128);
    }
    const shadowPlane = new THREE.Mesh(
      new THREE.PlaneGeometry(6.8, 4.4),
      new THREE.MeshBasicMaterial({
        map: new THREE.CanvasTexture(shadowTexCanvas),
        transparent: true,
        depthWrite: false,
        opacity: 0.72,
      })
    );
    shadowPlane.rotation.x = -Math.PI / 2;
    shadowPlane.position.set(0, -1.85, -0.1);
    this.shadowPlane = shadowPlane;
    this.scene.add(shadowPlane);

    this.orbit = new OrbitControls(this.camera, canvas);
    this.orbit.target.set(...CAMERA_PRESETS[0].target);
    this.orbit.enablePan = false;
    this.orbit.enableDamping = true;
    this.orbit.dampingFactor = 0.09;
    this.orbit.rotateSpeed = 0.82;
    this.orbit.zoomSpeed = 0.75;
    this.orbit.minDistance = 4.2;
    this.orbit.maxDistance = 12.5;
    this.orbit.minPolarAngle = 0.12;
    this.orbit.maxPolarAngle = Math.PI - 0.12;
    this.orbit.update();

    this.orbit.addEventListener("start", () => {
      this.camTween.active = false;
      this.dragging = true;
      this.markDirty();
    });
    this.orbit.addEventListener("change", () => {
      this.markDirty();
      if (this.dragging) {
        const az = Math.round(THREE.MathUtils.radToDeg(this.orbit.getAzimuthalAngle()));
        const pol = Math.round(90 - THREE.MathUtils.radToDeg(this.orbit.getPolarAngle()));
        this.callbacks.onOrbitChange?.(az, pol);
      }
    });
    this.orbit.addEventListener("end", () => {
      this.dragging = false;
      this.markDirty();
    });

    canvas.addEventListener("pointerdown", this.onPointerDown);
    canvas.addEventListener("pointermove", this.onPointerMove);
    canvas.addEventListener("pointerup", this.onPointerUp);
    canvas.addEventListener("pointerleave", this.onPointerLeave);
    document.addEventListener("visibilitychange", this.onVisibilityChange);

    this.resizeObs = new ResizeObserver(() => this.resize());
    this.resizeObs.observe(container);
    this.resize();

    void this.loadModel();
    this.prevTime = performance.now();
    this.kickRaf();
  }

  private async loadModel() {
    try {
      const loader = new GLTFLoader();
      const gltf = await loader.loadAsync("/models/dualsense.glb");
      if (this.disposed) return;

      gltf.scene.updateMatrixWorld(true);
      const meshes: THREE.Mesh[] = [];
      gltf.scene.traverse((obj) => {
        if ((obj as THREE.Mesh).isMesh) meshes.push(obj as THREE.Mesh);
      });

      for (const srcMesh of meshes) {
        const geometry = srcMesh.geometry.clone().applyMatrix4(srcMesh.matrixWorld);
        const origMat = Array.isArray(srcMesh.material) ? srcMesh.material[0] : srcMesh.material;
        let mat: THREE.MeshStandardMaterial;

        if (origMat.name === "Material.002") {
          mat = new THREE.MeshPhysicalMaterial({
            name: "Material.002",
            color: "#2b2f3b",
            roughness: 0.24,
            metalness: 0.0,
            clearcoat: 0.82,
            clearcoatRoughness: 0.14,
          });
        } else {
          mat = origMat.clone() as THREE.MeshStandardMaterial;
        }

        if (mat.map) {
          mat.map.anisotropy = Math.min(8, this.renderer.capabilities.getMaxAnisotropy());
        }

        const isDarkDetail = /^(ps-mount|mute-mount|white-shell-detail)/.test(srcMesh.name);
        if (["front_body", "VRayMtl55"].includes(mat.name) && !isDarkDetail) {
          mat.metalness = 0.03;
          mat.roughness = mat.name === "front_body" ? 0.44 : 0.56;
          this.shellMaterials.push(mat);
        } else if (isDarkDetail || mat.name === "front_body.001") {
          mat.color.set("#14151a");
          mat.roughness = 0.48;
          mat.metalness = 0.02;
        } else if (mat.name === "VRayMtl33") {
          // Thumbstick soft rubber head & shaft
          mat.color.set("#1f2128");
          mat.roughness = 0.72;
          mat.metalness = 0;
        } else if (mat.name === "front_body.002") {
          mat.color.set("#171920");
          mat.roughness = 0.68;
          mat.metalness = 0;
        } else if (mat.name === "VRayMtl37") {
          // Triggers / Bumpers / Touchpad trim
          mat.color.set("#1c1e26");
          mat.roughness = 0.46;
          mat.metalness = 0.03;
        } else if (srcMesh.userData.control === "ps") {
          mat.color.set("#14151a");
          mat.metalness = 0.16;
          mat.roughness = 0.28;
        } else if (mat.name === "Material.008") {
          // Flanking touchpad LED lightbars
          mat.toneMapped = false;
          this.lightMaterials.push(mat);
        } else if (mat.name === "Material.010") {
          mat.color.set("#16181e");
          mat.emissive.set("#000000");
          mat.emissiveIntensity = 0;
        }

        if (["Material.002", "Material.009", "Material.007"].includes(mat.name)) {
          this.buttonMaterials.push(mat);
        }
        if (mat.transparent) {
          mat.depthWrite = false;
          mat.polygonOffset = true;
          mat.polygonOffsetFactor = -1;
        }

        mat.userData.restColor = mat.color.clone();
        mat.userData.restEmissive = mat.emissive ? mat.emissive.clone() : new THREE.Color(0x000000);
        mat.userData.restEmissiveIntensity = mat.emissiveIntensity ?? 0;

        const mesh = new THREE.Mesh(geometry, mat);
        mesh.name = srcMesh.name;
        mesh.userData = { ...srcMesh.userData };
        mesh.castShadow = !mat.transparent;
        mesh.receiveShadow = true;

        const ctrlId = srcMesh.userData.control as string | undefined;
        if (ctrlId && ctrlId !== "lights") {
          if (!this.controls.has(ctrlId)) {
            const grp = new THREE.Group();
            grp.name = ctrlId;
            grp.userData.control = ctrlId;
            this.controls.set(ctrlId, grp);
            this.modelGroup.add(grp);
          }
          this.controls.get(ctrlId)!.add(mesh);
        } else {
          this.modelGroup.add(mesh);
        }
      }

      // Bake physical rotation pivots for thumbsticks & L2/R2 triggers just like dualsense-studio
      for (const [id, group] of this.controls) {
        const bounds = new THREE.Box3().setFromObject(group);
        const pivot = bounds.getCenter(new THREE.Vector3());
        if (id.endsWith("-stick")) pivot.z = 0.74;
        if (id === "l2" || id === "r2") {
          pivot.y = bounds.max.y - 0.10;
          pivot.z = bounds.max.z - 0.10;
        }
        for (const child of group.children) {
          if ((child as THREE.Mesh).isMesh) {
            (child as THREE.Mesh).geometry.translate(-pivot.x, -pivot.y, -pivot.z);
          }
        }
        group.position.copy(pivot);
        group.userData.rest = pivot.clone();
      }

      for (const id of ["triangle", "circle", "cross", "square", "up", "down", "left", "right"]) {
        const group = this.controls.get(id);
        if (!group) continue;
        const cap = group.children.find(
          (ch) => (ch as THREE.Mesh).isMesh && ((ch as THREE.Mesh).material as THREE.Material).name === "Material.002"
        ) as THREE.Mesh | undefined;
        if (cap) createSymbolDecal(id, cap, group, this.symbolMaterials);
      }

      // Center shadow plane dynamically beneath actual loaded DualSense grip tips.
      const modelBox = new THREE.Box3().setFromObject(this.modelGroup);
      this.shadowPlane.position.y = modelBox.min.y - 0.16;

      this.setThemeLook(this.look);
      this.ready = true;
      this.markDirty();
      this.callbacks.onLoaded?.();
    } catch (err) {
      this.callbacks.onError?.(err);
    }
  }

  setThemeLook(look: DS5ThemeLook) {
    this.look = look;
    const symbolColor = look.isLight ? "#626b7f" : "#96a0b6";
    const shellColor = look.isLight ? "#eceef4" : "#22252e";
    const buttonColor = look.isLight ? "#d2d6e0" : "#282b36";

    for (const mat of this.shellMaterials) {
      mat.color.set(shellColor);
      mat.userData.restColor = mat.color.clone();
    }
    for (const mat of this.buttonMaterials) {
      mat.color.set(buttonColor);
      mat.userData.restColor = mat.color.clone();
    }
    for (const mat of this.symbolMaterials) {
      mat.color.set(symbolColor);
    }
    this.applyLightbarMaterials();
    this.markDirty();
  }

  setLightbarRgb(rgb: [number, number, number] | null | undefined) {
    const next = rgb ?? null;
    if (
      next &&
      this.overrideRgb &&
      next[0] === this.overrideRgb[0] &&
      next[1] === this.overrideRgb[1] &&
      next[2] === this.overrideRgb[2]
    ) {
      return;
    }
    if (!next && !this.overrideRgb) return;
    this.overrideRgb = next ? [next[0], next[1], next[2]] : null;
    this.applyLightbarMaterials();
    this.markDirty();
  }

  private applyLightbarMaterials() {
    for (const mat of this.lightMaterials) {
      if (this.overrideRgb) {
        const [r, g, b] = this.overrideRgb;
        if (r === 0 && g === 0 && b === 0) {
          mat.emissive.setRGB(0, 0, 0);
          mat.color.set("#16181e");
          mat.emissiveIntensity = 0;
        } else {
          const c = new THREE.Color(r / 255, g / 255, b / 255);
          mat.emissive.copy(c);
          mat.color.copy(c).multiplyScalar(0.62);
          mat.emissiveIntensity = 1.25;
        }
      } else {
        const ledColor = new THREE.Color(this.look.isLight ? this.look.accentHex : this.look.iceHex);
        mat.emissive.copy(ledColor);
        mat.color.copy(ledColor).multiplyScalar(0.55);
        mat.emissiveIntensity = this.look.isLight ? 0.9 : 1.15;
      }
      mat.userData.restEmissive = mat.emissive.clone();
      mat.userData.restEmissiveIntensity = mat.emissiveIntensity;
    }
  }

  setLiveInput(next: Partial<DualSenseLiveInput>) {
    let changed = false;
    (Object.keys(next) as Array<keyof DualSenseLiveInput>).forEach((k) => {
      if (next[k] !== undefined && this.liveInput[k] !== next[k]) {
        (this.liveInput[k] as unknown) = next[k];
        changed = true;
      }
    });
    if (changed) this.markDirty();
  }

  flyToPreset(preset: CameraPreset) {
    this.camTween.targetPos.set(...preset.position);
    this.camTween.targetLook.set(...preset.target);
    this.camTween.active = true;
    this.markDirty();
  }

  private pickZone(clientX: number, clientY: number): DS5Zone {
    if (!this.ready) return "none";
    const rect = this.canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return "none";
    this.cursorNdc.set(
      ((clientX - rect.left) / rect.width) * 2 - 1,
      -((clientY - rect.top) / rect.height) * 2 + 1
    );
    this.modelGroup.updateMatrixWorld(true);
    this.raycaster.setFromCamera(this.cursorNdc, this.camera);
    const hits = this.raycaster.intersectObject(this.modelGroup, true);
    if (!hits.length) return "none";
    const obj = hits[0].object;
    const ctrl = (obj.userData.control ?? obj.parent?.userData.control) as string | undefined;
    return mapControlToZone(ctrl);
  }

  private onPointerDown = (ev: PointerEvent) => {
    if (ev.button !== 0) return;
    this.ptrDownPos = { x: ev.clientX, y: ev.clientY };
  };

  private onPointerMove = (ev: PointerEvent) => {
    if (this.dragging) return;
    const z = this.pickZone(ev.clientX, ev.clientY);
    if (z !== this.hoverZone) {
      this.hoverZone = z;
      this.callbacks.onHoverZone?.(z);
      this.markDirty();
    }
  };

  private onPointerUp = (ev: PointerEvent) => {
    if (this.ptrDownPos) {
      const dist = Math.hypot(ev.clientX - this.ptrDownPos.x, ev.clientY - this.ptrDownPos.y);
      this.ptrDownPos = null;
      if (dist < 5) {
        const z = this.pickZone(ev.clientX, ev.clientY);
        if (z !== "none") this.callbacks.onClickZone?.(z);
      }
    }
  };

  private onPointerLeave = () => {
    this.ptrDownPos = null;
    if (this.hoverZone !== "none") {
      this.hoverZone = "none";
      this.callbacks.onHoverZone?.("none");
      this.markDirty();
    }
  };

  private onVisibilityChange = () => {
    if (document.hidden) {
      if (this.rafId) {
        cancelAnimationFrame(this.rafId);
        this.rafId = 0;
      }
    } else {
      this.prevTime = performance.now();
      this.markDirty();
    }
  };

  private kickRaf() {
    if (this.disposed || this.inAnimate || this.rafId !== 0 || document.hidden) return;
    this.prevTime = performance.now();
    this.rafId = requestAnimationFrame(this.animate);
  }

  private markDirty() {
    this.dirty = true;
    this.kickRaf();
  }

  resize() {
    const rect = this.container.getBoundingClientRect();
    if (rect.width < 10 || rect.height < 10) return;
    const w = Math.round(rect.width);
    const h = Math.round(rect.height);
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    this.camera.updateProjectionMatrix();
    this.markDirty();
  }

  private animate = (now: number) => {
    this.rafId = 0;
    if (this.disposed || document.hidden) return;
    this.inAnimate = true;

    try {
      const dt = Math.min(0.05, Math.max(0.001, (now - this.prevTime) / 1000));
      this.prevTime = now;
      const blend = 1 - Math.exp(-16 * dt);

      if (this.camTween.active) {
        const camBlend = 1 - Math.exp(-10 * dt);
        this.camera.position.lerp(this.camTween.targetPos, camBlend);
        this.orbit.target.lerp(this.camTween.targetLook, camBlend);
        this.orbit.update();
        if (
          this.camera.position.distanceTo(this.camTween.targetPos) < 0.01 &&
          this.orbit.target.distanceTo(this.camTween.targetLook) < 0.005
        ) {
          this.camera.position.copy(this.camTween.targetPos);
          this.orbit.target.copy(this.camTween.targetLook);
          this.camTween.active = false;
        }
        this.dirty = true;
      } else if (this.orbit.update()) {
        this.dirty = true;
      }

      if (this.ready) {
        const hoverTint = new THREE.Color(this.look.accentHex);
        const btns = decodeDs5Buttons(this.liveInput.rawButtons, this.liveInput.rawSpecial);
        const pressTravel: Record<string, number> = {
          "left-stick": btns.l3 ? 0.022 : 0,
          "right-stick": btns.r3 ? 0.022 : 0,
          touchpad: btns.touchpad ? 0.016 : 0,
          l1: btns.l1 || this.liveInput.l1 ? 0.025 : 0,
          r1: btns.r1 || this.liveInput.r1 ? 0.025 : 0,
          up: btns.up ? 0.018 : 0,
          down: btns.down ? 0.018 : 0,
          left: btns.left ? 0.018 : 0,
          right: btns.right ? 0.018 : 0,
          triangle: btns.triangle ? 0.018 : 0,
          circle: btns.circle ? 0.018 : 0,
          cross: btns.cross ? 0.018 : 0,
          square: btns.square ? 0.018 : 0,
          create: btns.create ? 0.014 : 0,
          options: btns.options ? 0.014 : 0,
          ps: btns.ps ? 0.014 : 0,
          mute: btns.mute ? 0.014 : 0,
        };
        const stickLActive = btns.l3 || Math.hypot(this.liveInput.lx, this.liveInput.ly) > 0.08;
        const stickRActive = btns.r3 || Math.hypot(this.liveInput.rx, this.liveInput.ry) > 0.08;

        for (const [id, group] of this.controls) {
          const rest = group.userData.rest as THREE.Vector3 | undefined;
          if (!rest) continue;

          const z = mapControlToZone(id);
          const isHovered = this.hoverZone !== "none" && z === this.hoverZone;

          if (id === "left-stick" || id === "right-stick") {
            const isL = id === "left-stick";
            const tx = isL ? (this.liveInput.lx || (isHovered ? 0.55 : 0)) : (this.liveInput.rx || (isHovered ? -0.55 : 0));
            const ty = isL ? (this.liveInput.ly || (isHovered ? -0.35 : 0)) : (this.liveInput.ry || (isHovered ? 0.35 : 0));
            const drx = ty * 0.30 - group.rotation.x;
            const dry = tx * 0.30 - group.rotation.y;
            if (Math.abs(drx) > 0.001 || Math.abs(dry) > 0.001) {
              group.rotation.x += drx * blend;
              group.rotation.y += dry * blend;
              this.dirty = true;
            }
          } else if (id === "l2" || id === "r2") {
            const rawPull = id === "l2" ? Math.max(this.liveInput.l2, btns.l2Btn ? 0.25 : 0) : Math.max(this.liveInput.r2, btns.r2Btn ? 0.25 : 0);
            const pull = Math.max(rawPull, isHovered ? 0.85 : 0);
            const drx = -pull * 0.22 - group.rotation.x;
            if (Math.abs(drx) > 0.001) {
              group.rotation.x += drx * blend;
              this.dirty = true;
            }
          }

          if (id in pressTravel) {
            const hoverDepress = isHovered && (id === "l1" || id === "r1" || id === "touchpad") ? (id === "touchpad" ? 0.016 : 0.025) : 0;
            const dz = rest.z - Math.max(pressTravel[id], hoverDepress) - group.position.z;
            if (Math.abs(dz) > 0.0005) {
              group.position.z += dz * blend;
              this.dirty = true;
            }
          }

          const isLiveActive =
            id === "left-stick"
              ? stickLActive
              : id === "right-stick"
                ? stickRActive
                : id === "l2"
                  ? this.liveInput.l2 > 0.05 || btns.l2Btn
                  : id === "r2"
                    ? this.liveInput.r2 > 0.05 || btns.r2Btn
                    : pressTravel[id] > 0;
          const glowTarget = isHovered || isLiveActive ? 1 : 0;
          const prevGlow = (group.userData.glow as number | undefined) ?? 0;
          const nextGlow = prevGlow + (glowTarget - prevGlow) * blend;
          if (Math.abs(nextGlow - prevGlow) > 0.002) {
            group.userData.glow = nextGlow;
            this.dirty = true;
            for (const child of group.children) {
              const m = (child as THREE.Mesh).material as THREE.MeshStandardMaterial | undefined;
              if (!m || !m.emissive || m.name === "Material.008") continue;
              const baseE = (m.userData.restEmissive as THREE.Color | undefined) ?? new THREE.Color(0x000000);
              const baseI = (m.userData.restEmissiveIntensity as number | undefined) ?? 0;
              m.emissive.copy(baseE).lerp(hoverTint, nextGlow * 0.42);
              m.emissiveIntensity = baseI + nextGlow * 0.55;
            }
          }
        }
      }

      if (this.dirty) {
        this.renderer.render(this.scene, this.camera);
        this.dirty = false;
      }
    } finally {
      this.inAnimate = false;
    }

    if (this.camTween.active || this.dragging) {
      this.kickRaf();
    }
  };

  dispose() {
    this.disposed = true;
    if (this.rafId) {
      cancelAnimationFrame(this.rafId);
      this.rafId = 0;
    }
    this.resizeObs.disconnect();
    this.orbit.dispose();
    this.canvas.removeEventListener("pointerdown", this.onPointerDown);
    this.canvas.removeEventListener("pointermove", this.onPointerMove);
    this.canvas.removeEventListener("pointerup", this.onPointerUp);
    this.canvas.removeEventListener("pointerleave", this.onPointerLeave);
    document.removeEventListener("visibilitychange", this.onVisibilityChange);
    this.scene.environment = null;
    this.scene.traverse((obj) => {
      if ((obj as THREE.Mesh).isMesh) {
        const m = obj as THREE.Mesh;
        m.geometry.dispose();
        const mats = Array.isArray(m.material) ? m.material : [m.material];
        for (const mat of mats) {
          if ((mat as THREE.MeshStandardMaterial).map instanceof THREE.CanvasTexture) {
            (mat as THREE.MeshStandardMaterial).map!.dispose();
          }
          mat.dispose();
        }
      }
    });
    this.envTex.dispose();
    this.renderer.dispose();
  }
}
