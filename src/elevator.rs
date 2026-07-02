struct Elevator {
    max_floor: i32,
    min_floor: i32,
    current_floor: i32,
}

impl Elevator {
    pub fn new(max_floor: i32, min_floor: i32) -> Self {
        Elevator {
            max_floor,
            min_floor,
            current_floor: 0,
        }
    }

    pub fn go_to_floor(&mut self, floor: i32) {
        if floor > self.current_floor {
            if floor <= self.max_floor {
                self.current_floor = floor;
            } else {
                self.current_floor = self.max_floor;
            };
        } else {
            if floor >= self.min_floor {
                self.current_floor = floor;
            } else {
                self.current_floor = self.min_floor;
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_elevators_are_created_at_ground_floor() {
        let elevator = Elevator::new(10, 0);
        assert_eq!(elevator.current_floor, 0);
    }

    #[test]
    fn elevators_can_move_to_different_floors() {
        let mut elevator = Elevator::new(10, 0);
        elevator.go_to_floor(5);
        assert_eq!(elevator.current_floor, 5);
    }

    #[test]
    fn elevator_cannot_move_beyond_limits() {
        let mut elevator = Elevator::new(10, 0);
        elevator.go_to_floor(11);
        assert_eq!(elevator.current_floor, elevator.max_floor);
        elevator.go_to_floor(-1);
        assert_eq!(elevator.current_floor, elevator.min_floor);
    }
}
