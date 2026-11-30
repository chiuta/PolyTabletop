# polytabletop-scene

Scenă 2D independentă de backend (primitive de desen + zone clicabile) pentru toate jocurile
PolyTabletop. Rust pur, fără dependențe, compilează pentru `wasm32`.

## Vederea 2D „plată” (`polytabletop_scene::flat`)

2D și 3D sunt două randări diferite ale aceleiași scene: 3D extrudează modele cu perspectivă, lumină și umbre; 2D este o planșă
plată de sus. `flat::flatten(&mut scene)` (aplicat de `Match::scene_json` și de vederea 2D din GUI) înlocuiește gradientele cu
culori pline (și fundalul), scoate umbrele (și umbrele „desenate” sub jetoane), ridică textul mic la minimum 10,5 px și setează `scene.flat = true`
(`"flat":true` în JSON): backend-urile desenează atunci jetoanele ca simboluri plate cu contur gros și glif, cărțile ca fișe
simple, zarurile / domino ca pătrate conturate, panourile ca casete. Zonele clicabile nu se schimbă.

## Prezentare 3D (`polytabletop_scene::d3`)

Stratul 3D ia aceeași `Scene` 2D (planul mesei, `z = 0`) și o extrudează: celule/dreptunghiuri =
plăci joase (0,4–1), panouri ridicate cu bizot, jetoane = cilindri/pioni/prisme, cercuri = discuri,
zaruri = cuburi reale cu puncte pe fețele vizibile, cărți/domino = plăci subțiri (cele selectabile
plutesc ușor în funcție de `time`, cea selectată se înclină), `Gauge` = bară ridicată; liniile și textul
stau pe masă. Lumină direcțională + ambient, umbrire pe față, umbre de contact, masă cu margine și
picioare, gradient de fundal din skin. Sortare înapoi → înainte (nivel de stivuire, apoi distanța
centroidului, apoi z). Tot codul e propriu (fără wgpu/three).

```rust
use polytabletop_scene::d3::{render3, frame_json, pick, Camera};
let mut cam = Camera::default();          // vedere 3/4
cam.orbit(dx, dy);                        // drag: yaw 360°, pitch -90°..+90° (și de sub masă)
cam.zoom(0.9);                            // rotiță / pinch (dist 0.06..12, 1 = masa încape)
cam.pan_px(dx, dy, (scene.w, scene.h), (vw, vh)); // click dreapta / două degete
cam.reset();                              // dublu-click (camera de bază 0.95; pentru încadrare: d3::home_camera)
let frame = render3(&scene, &cam, (vw, vh), time_secs, dark);
let json = frame_json(&frame);
let hit: Option<usize> = pick(&scene, &cam, (vw, vh), x, y); // index în scene.hits, apoi scene.click(&pick, i)
```

* `Camera { yaw, pitch, dist, fov, pan }`, `Camera::top_down()`, `Camera::bottom_up()`, `orbit`, `zoom`,
  `pan_px`, `lerp`. Orientarea e calculată analitic (fără roll), deci nu există blocaj gimbal;
  valorile nefinite sunt reparate.
* Privită de dedesubt (`pitch < 0`) se vede doar fața de jos a mesei (piesele sunt ascunse de blat);
  `pick` întoarce `None`. Textul se întoarce spre cameră când s-ar vedea pe dos.
* `Frame3 { w, h, ops, bg }`; `ops` sunt `Op3::{Poly, Ellipse, Text, Shadow}` în ordinea desenării
  (maximum `MAX_OPS`). Scenele foarte mari scad automat nivelul de detaliu.
* `Op3::Text`: `translate(x,y); rotate(rot); transform(skew[1],0,skew[0],1,0,0)`, font `size` px,
  baseline la mijloc, aliniere 0/1/2. `Op3::Shadow`: poligon negru cu `alpha` și estompare `blur` px.
* JSON (`frame_json`): `{"w","h","bg":[top,bottom],"ops":[...]}` cu operațiile
  `["p",[x,y,...],fill,stroke]`, `["e",cx,cy,rx,ry,rot,fill,stroke]`,
  `["t",x,y,"text",size,color,bold,align,rot,skx,sx]`, `["s",[x,y,...],alpha,blur]`;
  culorile sunt `[r,g,b,a]`, `stroke` este `0` sau `[[r,g,b,a],lățime]`.
* WebAssembly (`polytabletop-web`): `Match::scene3d_json(w,h,yaw,pitch,dist,time,dark)`,
  `scene3d_click(x,y,w,h,yaw,pitch,dist)`, `cam3_orbit/zoom/pan/reset/preset/json`.

**Camera de pornire** (`d3::home_camera(&scene, viewport)`, `Camera::home(table, vp)`, `d3::top_camera`): încadrează toată masa
(colțurile și înălțimea pieselor) cu margine, alege înclinarea din aspectul viewportului și al mesei (0,8–1,2 rad: telefon portret →
mai de sus, masă înaltă într-o fereastră lată → mai jos), centrează masa încadrată (`pan.1`) și are `dist = 1`. Se recalculează la
start de joc și la redimensionare cât timp utilizatorul n-a mișcat camera; resetul revine la ea. WebAssembly: `cam3_home(w,h)` (JSON,
fără a schimba starea) și `cam3_fit(w,h)` (o aplică). `tests/fit_flat.rs` verifică cele 1200 de jocuri la patru viewporturi.

Testele `tests/d3_all.rs` randează cele 1200 de jocuri la zece camere (inclusiv sub masă, pitch ±90°,
zoom minim/maxim, valori nevalide) și verifică coordonate finite, plafonul de operații, JSON valid și
`pick` pe centrul fiecărei zone.
