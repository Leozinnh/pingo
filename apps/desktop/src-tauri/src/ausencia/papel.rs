//! O pincel da bagunça: formas simples, em pixels da tela, com as bordas suaves.

/// Um retângulo em pixels; a direita e a base ficam de fora.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ret {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Ret {
    /// Em volta destes limites, com folga para a borda suave.
    pub fn em_volta(x0: f64, y0: f64, x1: f64, y1: f64) -> Ret {
        Ret {
            x0: (x0 - 1.0).floor() as i32,
            y0: (y0 - 1.0).floor() as i32,
            x1: (x1 + 1.0).ceil() as i32,
            y1: (y1 + 1.0).ceil() as i32,
        }
    }

    pub fn dentro_de(self, l: i32, a: i32) -> Option<Ret> {
        let r = Ret { x0: self.x0.max(0), y0: self.y0.max(0), x1: self.x1.min(l), y1: self.y1.min(a) };
        (r.x0 < r.x1 && r.y0 < r.y1).then_some(r)
    }

    pub fn juntar(self, outro: Ret) -> Ret {
        Ret {
            x0: self.x0.min(outro.x0),
            y0: self.y0.min(outro.y0),
            x1: self.x1.max(outro.x1),
            y1: self.y1.max(outro.y1),
        }
    }
}

/// Em RGB.
pub type Cor = [u8; 3];

/// Uma imagem do tamanho do monitor, em BGRA já multiplicado pela transparência.
pub struct Papel<'a> {
    pub pixels: &'a mut [[u8; 4]],
    pub l: i32,
    pub a: i32,
    /// Onde se desenhou, para só atualizar isso na tela.
    pub sujos: &'a mut Vec<Ret>,
}

impl Papel<'_> {
    /// `forca` diz, de 0 a 1, quanto de tinta vai em cada ponto.
    pub fn pintar(&mut self, r: Ret, cor: Cor, forca: impl Fn(f64, f64) -> f64) {
        self.cada(r, forca, |p, f| {
            let fica = 1.0 - f;
            for (c, tinta) in [cor[2], cor[1], cor[0], 255].into_iter().enumerate() {
                p[c] = (p[c] as f32 * fica + tinta as f32 * f + 0.5) as u8;
            }
        });
    }

    /// Volta a mostrar o que está atrás.
    pub fn apagar(&mut self, r: Ret, forca: impl Fn(f64, f64) -> f64) {
        self.cada(r, forca, |p, f| *p = p.map(|v| (v as f32 * (1.0 - f)) as u8));
    }

    fn cada(&mut self, r: Ret, forca: impl Fn(f64, f64) -> f64, usar: impl Fn(&mut [u8; 4], f32)) {
        let Some(r) = r.dentro_de(self.l, self.a) else { return };
        for y in r.y0..r.y1 {
            let inicio = (y * self.l) as usize;
            let linha = &mut self.pixels[inicio + r.x0 as usize..inicio + r.x1 as usize];
            for (x, p) in (r.x0..).zip(linha) {
                let f = forca(x as f64 + 0.5, y as f64 + 0.5).clamp(0.0, 1.0) as f32;
                if f > 0.0 {
                    usar(p, f);
                }
            }
        }
        self.sujos.push(r);
    }

    /// Cobre tudo com uma cor só, sem misturar. Com `opaco` 0, limpa.
    pub fn encher(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, cor: Cor, opaco: f64) {
        let r = Ret { x0: x0 as i32, y0: y0 as i32, x1: x1 as i32, y1: y1 as i32 };
        let Some(r) = r.dentro_de(self.l, self.a) else { return };
        let p = [cor[2], cor[1], cor[0], 255].map(|v| (v as f64 * opaco) as u8);
        for y in r.y0..r.y1 {
            let inicio = (y * self.l) as usize;
            self.pixels[inicio + r.x0 as usize..inicio + r.x1 as usize].fill(p);
        }
        self.sujos.push(r);
    }

    pub fn disco(&mut self, x: f64, y: f64, raio: f64, cor: Cor, opaco: f64) {
        let r = Ret::em_volta(x - raio, y - raio, x + raio, y + raio);
        self.pintar(r, cor, |px, py| (raio + 0.5 - f64::hypot(px - x, py - y)).min(1.0) * opaco);
    }

    /// Mais forte no meio, sem borda.
    pub fn brilho(&mut self, x: f64, y: f64, raio: f64, cor: Cor, opaco: f64) {
        let r = Ret::em_volta(x - raio, y - raio, x + raio, y + raio);
        self.pintar(r, cor, |px, py| {
            let d = (1.0 - f64::hypot(px - x, py - y) / raio).max(0.0);
            d * d * opaco
        });
    }

    /// Um risco de pontas redondas.
    pub fn risco(&mut self, de: (f64, f64), ate: (f64, f64), grossura: f64, cor: Cor, opaco: f64) {
        let g = grossura / 2.0;
        let r =
            Ret::em_volta(de.0.min(ate.0) - g, de.1.min(ate.1) - g, de.0.max(ate.0) + g, de.1.max(ate.1) + g);
        self.pintar(r, cor, |x, y| (g + 0.5 - distancia(de, ate, x, y)).min(1.0) * opaco);
    }

    /// O mesmo risco, falhado como giz.
    pub fn giz(&mut self, de: (f64, f64), ate: (f64, f64), grossura: f64, cor: Cor) {
        let g = grossura / 2.0;
        let r =
            Ret::em_volta(de.0.min(ate.0) - g, de.1.min(ate.1) - g, de.0.max(ate.0) + g, de.1.max(ate.1) + g);
        self.pintar(r, cor, |x, y| {
            // Cheio ou quase nada: assim a emenda de dois riscos não aparece.
            let falha = if espalhar(x as u64, y as u64) > 0.28 { 0.92 } else { 0.1 };
            (g + 0.5 - distancia(de, ate, x, y)).min(1.0) * falha
        });
    }

    pub fn elipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, cor: Cor, opaco: f64) {
        let r = Ret::em_volta(x - rx, y - ry, x + rx, y + ry);
        self.pintar(r, cor, |px, py| {
            let d = f64::hypot((px - x) / rx, (py - y) / ry);
            ((1.0 - d) * rx.min(ry) + 0.5).min(1.0) * opaco
        });
    }

    /// Um retângulo girado, de cantos redondos. `meio` é a metade da largura e da altura.
    pub fn placa(
        &mut self,
        (x, y): (f64, f64),
        meio: (f64, f64),
        giro: f64,
        raio: f64,
        cor: Cor,
        opaco: f64,
    ) {
        let (sen, cos) = giro.sin_cos();
        let raio = raio.min(meio.0).min(meio.1);
        let (cx, cy) =
            ((meio.0 * cos).abs() + (meio.1 * sen).abs(), (meio.0 * sen).abs() + (meio.1 * cos).abs());
        self.pintar(Ret::em_volta(x - cx, y - cy, x + cx, y + cy), cor, |px, py| {
            let (dx, dy) = (px - x, py - y);
            let u = (dx * cos + dy * sen).abs() - meio.0 + raio;
            let v = (dy * cos - dx * sen).abs() - meio.1 + raio;
            let fora = f64::hypot(u.max(0.0), v.max(0.0)) + u.max(v).min(0.0) - raio;
            (0.5 - fora).min(1.0) * opaco
        });
    }

    /// Um polígono cheio, de qualquer formato.
    pub fn poligono(&mut self, pontos: &[(f64, f64)], cor: Cor, opaco: f64) {
        let (mut min, mut max) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for p in pontos {
            min = (min.0.min(p.0), min.1.min(p.1));
            max = (max.0.max(p.0), max.1.max(p.1));
        }
        if pontos.len() < 3 {
            return;
        }
        self.pintar(Ret::em_volta(min.0, min.1, max.0, max.1), cor, |x, y| {
            let (mut dentro, mut perto) = (false, f64::MAX);
            let mut antes = pontos[pontos.len() - 1];
            for &p in pontos {
                if (p.1 > y) != (antes.1 > y) && x < (antes.0 - p.0) * (y - p.1) / (antes.1 - p.1) + p.0 {
                    dentro = !dentro;
                }
                perto = perto.min(distancia(antes, p, x, y));
                antes = p;
            }
            let perto = if dentro { perto } else { -perto };
            (perto + 0.5).min(1.0) * opaco
        });
    }

    pub fn estrela(&mut self, x: f64, y: f64, raio: f64, giro: f64, cor: Cor, opaco: f64) {
        let pontos: Vec<_> = (0..10)
            .map(|i| {
                let r = if i % 2 == 0 { raio } else { raio * 0.48 };
                let angulo = giro + i as f64 * std::f64::consts::PI / 5.0 - std::f64::consts::FRAC_PI_2;
                (x + r * angulo.cos(), y + r * angulo.sin())
            })
            .collect();
        self.poligono(&pontos, cor, opaco);
    }

    /// Põe por cima uma imagem já multiplicada pela transparência.
    pub fn carimbo(&mut self, imagem: &[u8], largura: usize, x: i32, y: i32, opaco: f64) {
        let altura = (imagem.len() / 4 / largura) as i32;
        let r = Ret { x0: x, y0: y, x1: x + largura as i32, y1: y + altura };
        let Some(r) = r.dentro_de(self.l, self.a) else { return };
        let opaco = (opaco.clamp(0.0, 1.0) * 256.0) as u32;
        let imagem = imagem.as_chunks::<4>().0;
        for v in r.y0..r.y1 {
            let de = &imagem[(v - y) as usize * largura + (r.x0 - x) as usize..];
            let para = &mut self.pixels[(v * self.l + r.x0) as usize..(v * self.l + r.x1) as usize];
            for (para, de) in para.iter_mut().zip(de) {
                let fica = 255 - de[3] as u32 * opaco / 256;
                if fica < 255 {
                    for (p, d) in para.iter_mut().zip(de) {
                        *p = (*d as u32 * opaco / 256 + *p as u32 * fica / 255).min(255) as u8;
                    }
                }
            }
        }
        self.sujos.push(r);
    }
}

/// O contorno de um coração, com `raio` do meio até a ponta.
pub fn coracao(x: f64, y: f64, raio: f64, giro: f64) -> Vec<(f64, f64)> {
    let (sen, cos) = giro.sin_cos();
    (0..28)
        .map(|i| {
            let t = i as f64 / 28.0 * std::f64::consts::TAU;
            let u = 16.0 * t.sin().powi(3) / 17.0 * raio;
            let v = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
            let v = v / 17.0 * raio;
            (x + u * cos - v * sen, y + u * sen + v * cos)
        })
        .collect()
}

/// Do ponto até o risco.
fn distancia(de: (f64, f64), ate: (f64, f64), x: f64, y: f64) -> f64 {
    let (dx, dy) = (ate.0 - de.0, ate.1 - de.1);
    let comprimento = dx * dx + dy * dy;
    let t = if comprimento > 0.0 {
        (((x - de.0) * dx + (y - de.1) * dy) / comprimento).clamp(0.0, 1.0)
    } else {
        0.0
    };
    f64::hypot(x - de.0 - t * dx, y - de.1 - t * dy)
}

/// Um número de 0 a 1 que é sempre o mesmo para o mesmo lugar.
pub fn espalhar(a: u64, b: u64) -> f64 {
    let mut v = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    v = (v ^ (v >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    v ^= v >> 29;
    (v & 0xFFFF_FFFF) as f64 / 4_294_967_296.0
}

/// Sorteios sem depender de nada de fora.
pub struct Sorte(pub u64);

impl Sorte {
    pub fn fracao(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(1);
        espalhar(self.0, 7)
    }

    pub fn entre(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.fracao()
    }

    pub fn um_de<T: Copy>(&mut self, lista: &[T]) -> T {
        lista[(self.fracao() * lista.len() as f64) as usize]
    }

    pub fn embaralhar<T>(&mut self, lista: &mut [T]) {
        for i in (1..lista.len()).rev() {
            lista.swap(i, (self.fracao() * (i + 1) as f64) as usize);
        }
    }
}

/// De 0 a 1, saindo e chegando devagar.
pub fn suave(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
