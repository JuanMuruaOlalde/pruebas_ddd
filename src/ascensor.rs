struct Ascensor {
    planta_en_la_que_esta: i32,
}

impl Ascensor {
    fn new() -> Self {
        Ascensor {
            planta_en_la_que_esta: 0,
        }
    }

    fn mover_a(&mut self, piso: i32) {
        self.planta_en_la_que_esta = piso;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_ascensor_recien_creado_se_encuentra_en_la_planta_cero() {
        let ascensor = Ascensor::new();
        assert_eq!(ascensor.planta_en_la_que_esta, 0);
    }

    #[test]
    fn un_ascensor_puede_moverse_a_una_planta_concreta() {
        let mut ascensor = Ascensor::new();
        ascensor.mover_a(3);
        assert_eq!(ascensor.planta_en_la_que_esta, 3);
    }
}
