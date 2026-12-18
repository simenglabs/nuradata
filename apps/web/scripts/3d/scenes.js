// Scene 3D Nuradata 360. Setiap fungsi menerima (THREE, helpers) dan mengembalikan
// { group, camera? } yang dirender dengan latar transparan.
// Palet mengikuti token di src/routes/layout.css.
import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';

export const C = {
	ink: 0x232b31,
	ink700: 0x3a464d,
	alabaster: 0xdfe5db,
	sage: 0xd2dad0,
	alabaster400: 0xa2afa7,
	forest: 0x60746d,
	forest300: 0x8fa39b,
	lemon: 0xfffd73,
	pos: 0x7fb38f,
	neu: 0xa2afa7,
	neg: 0xe08a7e
};

const mat = (color, o = {}) =>
	new THREE.MeshPhysicalMaterial({
		color,
		roughness: 0.55,
		metalness: 0,
		clearcoat: 0.25,
		clearcoatRoughness: 0.4,
		...o
	});
const glow = (color, intensity = 0.9) =>
	new THREE.MeshStandardMaterial({
		color,
		emissive: color,
		emissiveIntensity: intensity,
		roughness: 0.3
	});
const shadowed = (m) => {
	m.castShadow = true;
	m.receiveShadow = true;
	return m;
};
const torus = (R, r, color, arc = Math.PI * 2, o) =>
	shadowed(new THREE.Mesh(new THREE.TorusGeometry(R, r, 48, 220, arc), mat(color, o)));
const sphere = (r, m) => shadowed(new THREE.Mesh(new THREE.SphereGeometry(r, 64, 48), m));
const rbox = (w, h, d, rad, m) =>
	shadowed(new THREE.Mesh(new RoundedBoxGeometry(w, h, d, 6, rad), m));

/* 1. Orbit — motif logo: cincin 360° terbuka + titik sinyal lemon */
export function orbit() {
	const g = new THREE.Group();
	const ring = torus(1.35, 0.2, C.alabaster, Math.PI * 2 * 0.8);
	ring.rotation.z = Math.PI * 0.62;
	g.add(ring);
	const inner = torus(0.82, 0.07, C.forest300);
	g.add(inner);
	const core = sphere(0.42, mat(C.ink, { roughness: 0.35, clearcoat: 0.8 }));
	g.add(core);
	const coreDot = sphere(0.12, glow(C.lemon));
	coreDot.position.set(0.18, 0.22, 0.36);
	g.add(coreDot);
	// titik sinyal di celah cincin
	const a = Math.PI * 0.62 - 0.32;
	const sig = sphere(0.22, glow(C.lemon, 0.6));
	sig.position.set(Math.cos(a) * 1.35, Math.sin(a) * 1.35, 0);
	g.add(sig);
	const outer = torus(1.95, 0.012, C.forest300);
	g.add(outer);
	// bit data mengambang
	[
		[1.85, -0.9, 0.3, C.pos, 0.09],
		[-1.7, 0.95, -0.2, C.neg, 0.08],
		[-1.25, -1.45, 0.4, C.neu, 0.1],
		[0.6, 1.9, 0.1, C.forest300, 0.07]
	].forEach(([x, y, z, c, s]) => {
		const b = rbox(s * 2, s * 2, s * 2, s * 0.4, mat(c));
		b.position.set(x, y, z);
		b.rotation.set(x, y, z);
		g.add(b);
	});
	g.rotation.set(-0.85, 0.35, 0.15);
	return { group: g, distance: 9.6 };
}

/* 2. Kumpulkan — tumpukan kartu artikel/percakapan */
export function collect() {
	const g = new THREE.Group();
	const colors = [C.ink700, C.forest300, C.sage, C.alabaster];
	colors.forEach((c, i) => {
		const card = rbox(2.0, 0.09, 1.35, 0.045, mat(c));
		card.position.set(i * 0.1 - 0.15, i * 0.32, -i * 0.12);
		card.rotation.y = 0.04 * i;
		g.add(card);
	});
	const top = g.children.at(-1);
	const deco = new THREE.Group();
	deco.position.copy(top.position);
	deco.rotation.copy(top.rotation);
	const dot = shadowed(
		new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.1, 0.05, 48), glow(C.pos, 0.35))
	);
	dot.position.set(-0.72, 0.07, -0.42);
	deco.add(dot);
	[
		[-0.1, -0.42, 0.95, C.ink],
		[-0.25, -0.12, 1.3, C.alabaster400],
		[-0.38, 0.1, 1.05, C.alabaster400],
		[-0.48, 0.32, 0.75, C.alabaster400]
	].forEach(([x, z, w, c], i) => {
		const bar = rbox(w, 0.04, 0.09, 0.02, mat(c));
		bar.position.set(i === 0 ? x : -0.85 + w / 2 + 0.03, 0.065, z);
		if (i === 0) bar.position.x = -0.55 + w / 2;
		deco.add(bar);
	});
	g.add(deco);
	// kartu yang "masuk" mengambang
	const incoming = rbox(1.1, 0.06, 0.75, 0.03, mat(C.alabaster));
	incoming.position.set(1.25, 1.85, 0.35);
	incoming.rotation.set(0.35, -0.5, 0.25);
	g.add(incoming);
	const s = sphere(0.07, glow(C.neg, 0.35));
	s.position.set(0.95, 1.95, 0.25);
	g.add(s);
	g.position.y = -0.55;
	g.rotation.set(0, -0.6, 0);
	return { group: g, distance: 6.2, elevation: 0.62 };
}

/* 3. Pahami — prisma AI di dalam orbit */
export function understand() {
	const g = new THREE.Group();
	const ico = shadowed(
		new THREE.Mesh(
			new THREE.IcosahedronGeometry(0.85, 0),
			mat(C.forest300, { flatShading: true, roughness: 0.35, clearcoat: 0.6 })
		)
	);
	ico.rotation.set(0.4, 0.3, 0);
	g.add(ico);
	const core = sphere(0.16, glow(C.lemon));
	core.position.set(0.05, 0.05, 0.88);
	g.add(core);
	const r1 = torus(1.45, 0.022, C.alabaster);
	r1.rotation.set(Math.PI / 2.4, 0.2, 0);
	g.add(r1);
	const r2 = torus(1.2, 0.022, C.forest);
	r2.rotation.set(Math.PI / 1.7, -0.5, 0.4);
	g.add(r2);
	const onRing = (ring, R, ang, color, r) => {
		const p = new THREE.Vector3(Math.cos(ang) * R, Math.sin(ang) * R, 0).applyEuler(ring.rotation);
		const s = sphere(r, mat(color, { roughness: 0.3, clearcoat: 0.8 }));
		s.position.copy(p);
		g.add(s);
	};
	onRing(r1, 1.45, 0.4, C.pos, 0.13);
	onRing(r1, 1.45, 3.6, C.neg, 0.11);
	onRing(r2, 1.2, 2.2, C.neu, 0.12);
	onRing(r2, 1.2, 5.3, C.lemon, 0.08);
	g.rotation.set(-0.1, 0, 0);
	return { group: g, distance: 7.2 };
}

/* 4. Sampaikan — grafik batang di atas panel */
export function deliver() {
	const g = new THREE.Group();
	const base = rbox(2.6, 0.16, 1.6, 0.08, mat(C.ink, { roughness: 0.4, clearcoat: 0.7 }));
	g.add(base);
	const hs = [0.5, 0.85, 0.65, 1.2, 1.65];
	const cs = [C.sage, C.forest300, C.sage, C.forest300, C.alabaster];
	hs.forEach((h, i) => {
		const b = rbox(0.32, h, 0.32, 0.06, mat(cs[i]));
		b.position.set(-0.96 + i * 0.48, 0.08 + h / 2, 0.1);
		g.add(b);
	});
	const pts = hs.map((h, i) => new THREE.Vector3(-0.96 + i * 0.48, 0.08 + h + 0.38, 0.1));
	const tube = shadowed(
		new THREE.Mesh(
			new THREE.TubeGeometry(new THREE.CatmullRomCurve3(pts), 120, 0.03, 16),
			glow(C.lemon, 0.5)
		)
	);
	g.add(tube);
	pts.forEach((p, i) => {
		if (i === pts.length - 1) {
			const s = sphere(0.09, glow(C.lemon, 0.8));
			s.position.copy(p);
			g.add(s);
		}
	});
	g.position.y = -0.55;
	g.rotation.y = -0.55;
	return { group: g, distance: 6.4, elevation: 0.45 };
}

/* 5. Sentimen — tiga bola positif / netral / negatif */
export function sentiment() {
	const g = new THREE.Group();
	const base = rbox(2.9, 0.18, 1.1, 0.09, mat(C.ink, { roughness: 0.4, clearcoat: 0.7 }));
	g.add(base);
	[
		[-0.95, 0.42, C.pos],
		[0.05, 0.55, C.neu],
		[1.0, 0.36, C.neg]
	].forEach(([x, r, c]) => {
		const s = sphere(r, mat(c, { roughness: 0.28, clearcoat: 0.9 }));
		s.position.set(x, 0.09 + r, 0);
		g.add(s);
	});
	const halo = torus(0.78, 0.014, C.lemon, Math.PI * 2, {
		emissive: C.lemon,
		emissiveIntensity: 0.6
	});
	halo.position.set(0.05, 0.64, 0);
	halo.rotation.x = Math.PI / 2.2;
	g.add(halo);
	g.position.y = -0.45;
	g.rotation.y = -0.35;
	return { group: g, distance: 6.6, elevation: 0.35 };
}

/* 6. Shield — keamanan akun (auth) */
export function shield() {
	const g = new THREE.Group();
	const s = new THREE.Shape();
	s.moveTo(0, 1.25);
	s.bezierCurveTo(0.45, 1.05, 0.8, 1.0, 1.0, 1.0);
	s.lineTo(1.0, 0.1);
	s.bezierCurveTo(1.0, -0.65, 0.45, -1.05, 0, -1.3);
	s.bezierCurveTo(-0.45, -1.05, -1.0, -0.65, -1.0, 0.1);
	s.lineTo(-1.0, 1.0);
	s.bezierCurveTo(-0.8, 1.0, -0.45, 1.05, 0, 1.25);
	const geo = new THREE.ExtrudeGeometry(s, {
		depth: 0.28,
		bevelEnabled: true,
		bevelThickness: 0.12,
		bevelSize: 0.1,
		bevelSegments: 8,
		curveSegments: 48
	});
	geo.center();
	const body = shadowed(new THREE.Mesh(geo, mat(C.sage, { roughness: 0.45, clearcoat: 0.5 })));
	g.add(body);
	// emblem: cincin logo
	const em = torus(0.42, 0.08, C.ink, Math.PI * 2 * 0.8, { roughness: 0.35, clearcoat: 0.8 });
	em.rotation.z = Math.PI * 0.62;
	em.position.set(0, 0.05, 0.3);
	g.add(em);
	const dot = sphere(0.09, glow(C.lemon));
	const a = Math.PI * 0.62 - 0.32;
	dot.position.set(Math.cos(a) * 0.42, 0.05 + Math.sin(a) * 0.42, 0.3);
	g.add(dot);
	const back = torus(1.75, 0.014, C.forest300);
	back.position.z = -0.4;
	g.add(back);
	g.rotation.set(-0.12, 0.45, 0.04);
	return { group: g, distance: 8.4 };
}

/* 7. Globe — jangkauan sumber, titik + busur */
export function globe() {
	const g = new THREE.Group();
	const R = 1.3;
	g.add(sphere(R * 0.97, mat(C.ink, { roughness: 0.6, clearcoat: 0.3 })));
	const N = 420;
	const dotGeo = new THREE.SphereGeometry(0.022, 10, 8);
	const inst = new THREE.InstancedMesh(dotGeo, mat(C.alabaster400, { roughness: 0.5 }), N);
	const pts = [];
	const m = new THREE.Matrix4();
	for (let i = 0; i < N; i++) {
		const y = 1 - (i / (N - 1)) * 2;
		const r = Math.sqrt(1 - y * y);
		const th = i * Math.PI * (3 - Math.sqrt(5));
		const p = new THREE.Vector3(Math.cos(th) * r, y, Math.sin(th) * r).multiplyScalar(R);
		pts.push(p);
		m.setPosition(p);
		inst.setMatrixAt(i, m);
	}
	g.add(inst);
	const pick = [37, 120, 151, 233, 260, 301, 88, 190];
	const colors = [C.pos, C.neg, C.lemon, C.neu, C.pos, C.lemon, C.neg, C.pos];
	pick.forEach((k, i) => {
		const s = sphere(0.055, glow(colors[i], 0.5));
		s.position.copy(pts[k]).multiplyScalar(1.01);
		g.add(s);
	});
	[
		[37, 151],
		[151, 260],
		[120, 233],
		[88, 190],
		[260, 301]
	].forEach(([a, b], i) => {
		const pa = pts[a],
			pb = pts[b];
		const mid = pa
			.clone()
			.add(pb)
			.multiplyScalar(0.5)
			.normalize()
			.multiplyScalar(R * 1.45);
		const curve = new THREE.QuadraticBezierCurve3(pa, mid, pb);
		const t = shadowed(
			new THREE.Mesh(
				new THREE.TubeGeometry(curve, 80, 0.012, 8),
				i % 2 ? mat(C.forest300) : glow(C.lemon, 0.45)
			)
		);
		g.add(t);
	});
	const ring = torus(1.9, 0.012, C.forest300);
	ring.rotation.x = Math.PI / 2.3;
	g.add(ring);
	g.rotation.set(0.35, -0.6, 0.12);
	return { group: g, distance: 9.0 };
}

export const scenes = { orbit, collect, understand, deliver, sentiment, shield, globe };
