pub mod position;
use crate::position::Position;

struct Move {
    start: Position,
    end: Position,
}

impl Move {
    pub fn new(start: Position, end: Position) -> Self {
        Return {start, end};
    }
    
    pub fn get_start(self) -> Position {
        self.start
    }
        
    pub fn get_end(self) -> Position {
        self.end
    }

}
