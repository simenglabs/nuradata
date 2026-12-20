import {
	AmbientLight,
	BoxGeometry,
	BufferGeometry,
	Color,
	DirectionalLight,
	DynamicDrawUsage,
	GridHelper,
	Group,
	IcosahedronGeometry,
	InstancedMesh,
	Line,
	LineBasicMaterial,
	LineLoop,
	MathUtils,
	Mesh,
	MeshBasicMaterial,
	MeshStandardMaterial,
	Object3D,
	OrthographicCamera,
	Scene,
	Vector3,
	WebGLRenderer
} from 'three';
import { regions, trend } from './story-data.js';

const gold = 0xffc990;
const cyan = 0x60dbec;
const violet = 0x9692ff;
const goldenAngle = Math.PI * (3 - Math.sqrt(5));
const samples = trend.flatMap(({ news, social }, day) => [
	...Array.from({ length: Math.round(social / 9) }, (_, row) => ({ day, row, news: false })),
	...Array.from({ length: Math.round(news / 9) }, (_, row) => ({ day, row, news: true }))
]);
const focus = new Vector3(0, 0.1, 0);

function ring(radius: number, material: LineBasicMaterial) {
	return new LineLoop(
		new BufferGeometry().setFromPoints(
			Array.from({ length: 100 }, (_, i) => {
				const angle = (i / 100) * Math.PI * 2;
				return new Vector3(Math.cos(angle) * radius, 0, Math.sin(angle) * radius);
			})
		),
		material
	);
}

function path(points: Vector3[], material: LineBasicMaterial) {
	return new Line(new BufferGeometry().setFromPoints(points), material);
}

export function createSignalScene(canvas: HTMLCanvasElement) {
	const renderer = new WebGLRenderer({
		canvas,
		alpha: true,
		antialias: true,
		powerPreference: 'low-power'
	});
	const scene = new Scene();
	const camera = new OrthographicCamera(-6, 6, 4, -4, 0.1, 70);
	const art = new Group();
	const key = new DirectionalLight(0xe0e9ff, 2.65);
	key.position.set(-5, 8, 7);
	const fill = new DirectionalLight(0x898dff, 2);
	fill.position.set(5, 0, -5);
	scene.add(art, key, fill, new AmbientLight(0xbacaff, 1.45));

	const grid = new GridHelper(13.5, 24, 0x52699c, 0x354772);
	grid.position.y = -2.2;
	grid.material.transparent = true;
	grid.material.opacity = 0.28;
	grid.material.depthWrite = false;
	art.add(grid);

	const orbit = new Group();
	const orbitLine = new LineBasicMaterial({
		color: 0xacaeff,
		transparent: true,
		depthWrite: false
	});
	for (const [radius, tilt, heading] of [
		[2.56, 0.17, 0.05],
		[3.04, 0.82, -0.55],
		[3.55, -0.58, 0.45],
		[4.21, 0.18, 0.05]
	]) {
		const track = ring(radius, orbitLine);
		track.rotation.set(tilt, 0, heading);
		orbit.add(track);
	}
	const core = new Mesh(
		new IcosahedronGeometry(1.83, 2),
		new MeshBasicMaterial({
			color: violet,
			wireframe: true,
			transparent: true,
			depthWrite: false
		})
	);
	orbit.add(core);
	art.add(orbit);

	const particleGeometry = new IcosahedronGeometry(0.185, 0);
	const particleMaterial = new MeshStandardMaterial({ roughness: 0.27, metalness: 0.25 });
	const nodes = new InstancedMesh(particleGeometry, particleMaterial, samples.length);
	nodes.instanceMatrix.setUsage(DynamicDrawUsage);
	nodes.frustumCulled = false;
	art.add(nodes);

	const map = new Group();
	const mapLine = new LineBasicMaterial({
		color: cyan,
		transparent: true,
		depthWrite: false
	});
	const mapBase = new MeshStandardMaterial({
		color: 0x26335d,
		transparent: true,
		depthWrite: false,
		roughness: 0.7
	});
	const baseGeometry = new BoxGeometry(1.16, 0.18, 1.16);
	regions.forEach(({ x, z }, index) => {
		const base = new Mesh(baseGeometry, mapBase);
		base.position.set(x, -2.01, z);
		base.rotation.y = Math.PI / 4;
		map.add(base);
		const marker = ring(index === 0 ? 1.05 : 0.7, mapLine);
		marker.position.set(x, -1.89, z);
		map.add(marker);
		if (index > 0) {
			const origin = regions[0];
			map.add(
				path(
					[
						new Vector3(origin.x, -1.9, origin.z),
						new Vector3((origin.x + x) / 2, -1, (origin.z + z) / 2),
						new Vector3(x, -1.9, z)
					],
					mapLine
				)
			);
		}
	});
	art.add(map);

	const trendLine = new LineBasicMaterial({
		color: 0x99b4fc,
		transparent: true,
		depthWrite: false
	});
	const chart = path([new Vector3(-4.4, -2.05, 0), new Vector3(4.4, -2.05, 0)], trendLine);
	art.add(chart);

	const dossier = new Group();
	const sheetMaterial = new MeshStandardMaterial({
		color: 0x535da5,
		metalness: 0.25,
		roughness: 0.38,
		transparent: true
	});
	const ruleMaterial = new LineBasicMaterial({
		color: 0xcad1ff,
		transparent: true,
		depthWrite: false
	});
	const sheetGeometry = new BoxGeometry(4.5, 0.14, 3.15);
	for (let index = 0; index < 3; index++) {
		const sheet = new Mesh(sheetGeometry, sheetMaterial);
		sheet.position.set(index * 0.28 - 0.35, index * 0.57 - 1.28, index * 0.15);
		dossier.add(sheet);
		if (index < 2) continue;
		for (let row = 0; row < 5; row++) {
			const { x, y, z } = sheet.position;
			dossier.add(
				path(
					[
						new Vector3(x - 1.65, y + 0.075, z + row * 0.45 - 0.98),
						new Vector3(x + (row === 0 ? 0.24 : 1.52), y + 0.075, z + row * 0.45 - 0.98)
					],
					ruleMaterial
				)
			);
		}
	}
	art.add(dossier);

	const positions = samples.map(({ day, row, news }, i) => {
		const angle = i * goldenAngle;
		const band = 1 - (i / (samples.length - 1)) * 2;
		const radius = 2.26 + Math.sin(i * 1.83) * 0.57;
		const equator = Math.sqrt(1 - band * band);
		const globe = new Vector3(
			Math.cos(angle) * radius * equator,
			band * radius,
			Math.sin(angle) * radius * equator
		);
		const timeline = new Vector3((day - 3) * 1.29 + (news ? -0.23 : 0.23), row * 0.28 - 1.93, 0);
		const place = regions[i % regions.length];
		const layer = Math.floor(i / regions.length);
		const pin = new Vector3(
			place.x + Math.cos(angle) * 0.24,
			-1.8 + (layer / (samples.length / regions.length)) * (place.count / regions[0].count) * 3.55,
			place.z + Math.sin(angle) * 0.24
		);
		const record = new Vector3(
			(i % 18) * 0.19 - 1.28,
			-0.015 + (i % 4) * 0.042,
			Math.floor(i / 18) * 0.46 - 0.63
		);
		return { globe, timeline, pin, record, angle, news };
	});

	const node = new Object3D();
	const target = new Vector3();
	const tint = new Color();
	const highlight = new Color(gold);
	const palettes = [new Color(violet), new Color(cyan)];
	let current: number | undefined;
	let last = 0;
	let sized = false;

	function resize() {
		const { width, height } = canvas.getBoundingClientRect();
		if (!width || !height) return;
		sized = true;
		const ratio = width / height;
		const halfHeight = Math.max(3.85, 4.9 / ratio);
		camera.left = -halfHeight * ratio;
		camera.right = halfHeight * ratio;
		camera.top = halfHeight;
		camera.bottom = -halfHeight;
		camera.updateProjectionMatrix();
		renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.6));
		renderer.setSize(width, height, false);
	}

	function draw(time: number, progress: number, pointerX: number, pointerY: number) {
		if (!sized) return;
		const dt = last ? Math.min((time - last) / 1000, 0.08) : 0.08;
		last = time;
		current = MathUtils.damp(current ?? progress, progress, 8, dt);
		const toTrend = MathUtils.smoothstep(current, 0, 1);
		const toMap = MathUtils.smoothstep(current, 1, 2);
		const toSource = MathUtils.smoothstep(current, 2, 3);
		const drift = 1 - toTrend;
		const seconds = time / 1000;

		orbit.visible = drift > 0.02;
		orbit.rotation.y = seconds * 0.19;
		orbit.rotation.z = 0.09 + Math.sin(seconds * 0.39) * 0.22;
		orbitLine.opacity = drift * 0.65;
		core.material.opacity = drift * 0.2;
		core.rotation.y = -seconds * 0.34;
		trendLine.opacity = toTrend * (1 - toMap) * 0.65;
		chart.visible = trendLine.opacity > 0.02;
		const mapWeight = toMap * (1 - toSource);
		map.visible = mapWeight > 0.02;
		mapLine.opacity = mapWeight * 0.65;
		mapBase.opacity = mapWeight;
		dossier.visible = toSource > 0.02;
		dossier.position.y = (1 - toSource) * -1.1;
		sheetMaterial.opacity = toSource;
		ruleMaterial.opacity = toSource * 0.68;

		camera.position.set(
			2.8 - toTrend * 2.75 + toMap * 2 - toSource * 3.15 + pointerX * 0.8,
			4.4 - toTrend * 1.15 + toMap * 8.05 + pointerY * 0.65,
			14.5 - toMap * 3.1 + toSource * 0.9
		);
		camera.lookAt(focus);
		art.rotation.y =
			drift * (0.1 + Math.sin(seconds * 0.45) * 0.34) - toMap * 0.1 + toSource * 0.17;

		positions.forEach(({ globe, timeline, pin, record, angle, news }, i) => {
			target.copy(globe).lerp(timeline, toTrend).lerp(pin, toMap).lerp(record, toSource);
			target.y += Math.sin(seconds * 1.4 + angle) * drift * 0.17;
			node.position.copy(target);
			node.rotation.set(0.28 + drift * Math.sin(seconds + angle), angle, 0.18);
			node.scale.setScalar((0.69 + (i % 6) * 0.105) * (1 - toSource * 0.51));
			node.updateMatrix();
			nodes.setMatrixAt(i, node.matrix);
			tint.copy(palettes[news ? 1 : 0]).lerp(highlight, i % 9 === 0 ? 0.95 : toSource * 0.42);
			nodes.setColorAt(i, tint);
		});
		nodes.instanceMatrix.needsUpdate = true;
		if (nodes.instanceColor) nodes.instanceColor.needsUpdate = true;
		renderer.render(scene, camera);
	}

	function dispose() {
		nodes.dispose();
		const geometries = new Set<{ dispose(): void }>();
		art.traverse((object) => {
			if (!(object instanceof Mesh || object instanceof Line)) return;
			const geometry: unknown = object.geometry;
			if (geometry instanceof BufferGeometry) geometries.add(geometry);
		});
		geometries.forEach((geometry) => geometry.dispose());
		for (const material of [
			grid.material,
			orbitLine,
			core.material,
			particleMaterial,
			mapLine,
			mapBase,
			trendLine,
			sheetMaterial,
			ruleMaterial
		]) {
			material.dispose();
		}
		renderer.dispose();
	}

	return { resize, draw, dispose };
}
