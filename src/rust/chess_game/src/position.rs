pub struct Position { x: u8, y: u8}

impl Position {
    pub fn new(x: u8, y: u8) -> Self {
        Position { x, y}
    }

    // getter for x
    pub fn get_x(&self) -> u8 {
        self.x 
    }

    // getter for y
    pub fn get_y(&self) -> u8 {
        self.y 
    }

}



