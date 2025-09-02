pub mod position;
use crate::position::Position;
pub mod move;
use crate::move::Move;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getting_x_and_y() {
        let pos = Position::new(5,10);
        assert_eq!(pos.get_x(), 5);
        assert_eq!(pos.get_y(), 10);
    }

    #[test]
    fn getting_start_and_end() {
        let move = Move::new(1,10);
        assert_eq!(move.get_start(), 1);
        assert_eq!(move.get_end(), 10);
    }
}
