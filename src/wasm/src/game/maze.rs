mod wall;
use wall::wall::*;

pub mod maze {
    use crate::game::Ghost;
    use crate::game::maze::Wall;
    use crate::game::{Color, HtmlImageElement, MAZE_SIZE, Point, Renderer};

    #[derive(Clone, Copy)]
    pub struct Maze {
        pub maze: [usize; MAZE_SIZE * MAZE_SIZE],
    }
    impl Maze {
        pub fn new(_maze: [usize; MAZE_SIZE * MAZE_SIZE]) -> Maze {
            Maze { maze: _maze }
        }
        pub fn get_start_position(&self) -> usize {
            self.maze.iter().position(|&x| x == 2).unwrap()
        }
        pub fn get_box_position(&self) -> usize {
            for i in 0..self.maze.len() {
                if self.maze[i] == 8 {
                    return i;
                }
            }
            return 0;
        }
        pub fn get_goal_position(&self) -> usize {
            for i in 0..self.maze.len() {
                if self.maze[i] == 9 {
                    return i;
                }
            }
            return 1;
        }
        pub fn get_ghosts_position(&self) -> Vec<usize> {
            let mut _index = Vec::new();
            for i in 0..self.maze.len() {
                if self.maze[i] == 3 {
                    _index.push(i);
                }
            }
            return _index;
        }
        pub fn get_maze(&self) -> [usize; MAZE_SIZE * MAZE_SIZE] {
            let _maze = self.maze.clone();
            _maze
        }
        pub fn check_wall(&self, _p: usize) -> bool {
            if self.maze[_p] == 1 {
                return false;
            }
            return true;
        }
        pub fn check_goal(&self, _p: usize) -> bool {
            if self.maze[_p] == 8 {
                return true;
            }
            return false;
        }
        pub fn draw(
            &self,
            renderer: &Renderer,
            _p: &usize,
            _d: char,
            image: HtmlImageElement,
            ghosts: &Vec<Ghost>,
        ) {
            let mut _pt: usize = 0;
            match _d {
                'n' => {
                    for i in [0, 2, 1] {
                        _pt = _p - 3 * MAZE_SIZE - 1 + i;
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, i as i16);
                            }
                            8 => {
                                Self::draw_goal_1(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_1(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p - 2 * MAZE_SIZE - 1 + i;
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 3) as i16);
                            }
                            8 => {
                                Self::draw_goal_2(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_2(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p - 1 * MAZE_SIZE - 1 + i;
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 6) as i16);
                            }
                            8 => {
                                Self::draw_goal_3(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_3(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        match self.maze[_p - 1 + i] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 9) as i16);
                            }
                            _ => {}
                        }
                    }
                }
                's' => {
                    for i in [0, 2, 1] {
                        _pt = _p + 3 * MAZE_SIZE + 1 - i;
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, i as i16);
                            }
                            8 => {
                                Self::draw_goal_1(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_1(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p + 2 * MAZE_SIZE + 1 - i;
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 3) as i16);
                            }
                            8 => {
                                Self::draw_goal_2(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_2(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p + 1 * MAZE_SIZE + 1 - i;
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 6) as i16);
                            }
                            8 => {
                                Self::draw_goal_3(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_3(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        match self.maze[_p + 1 - i] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 9) as i16);
                            }
                            _ => {}
                        }
                    }
                }
                'w' => {
                    for i in [0, 2, 1] {
                        _pt = _p - 3 - MAZE_SIZE * (i - 1);
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, i as i16);
                            }
                            8 => {
                                Self::draw_goal_1(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_1(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p - 2 - MAZE_SIZE * (i - 1);
                        match self.maze[_p - 2 - MAZE_SIZE * (i - 1)] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 3) as i16);
                            }
                            8 => {
                                Self::draw_goal_2(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_2(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p - 1 - MAZE_SIZE * (i - 1);
                        match self.maze[_p - 1 - MAZE_SIZE * (i - 1)] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 6) as i16);
                            }
                            8 => {
                                Self::draw_goal_3(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_3(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p - MAZE_SIZE * (i - 1);
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 9) as i16);
                            }
                            _ => {}
                        }
                    }
                }
                'e' => {
                    for i in [0, 2, 1] {
                        _pt = _p + 3 + MAZE_SIZE * (i - 1);
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, i as i16);
                            }
                            8 => {
                                Self::draw_goal_1(renderer, &i, &image);
                            }
                            9 => {}
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_1(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p + 2 + MAZE_SIZE * (i - 1);
                        match self.maze[_p + 2 + MAZE_SIZE * (i - 1)] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 3) as i16);
                            }
                            8 => {
                                Self::draw_goal_2(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_2(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        _pt = _p + 1 + MAZE_SIZE * (i - 1);
                        match self.maze[_pt] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 6) as i16);
                            }
                            8 => {
                                Self::draw_goal_3(renderer, &i, &image);
                            }
                            _ => {}
                        }
                        ghosts.iter().for_each(|_g| {
                            if _g.get_position() == _pt {
                                Self::draw_image_3(renderer, &i, _g.get_type(), &image)
                            }
                        });
                    }
                    for i in [0, 2, 1] {
                        match self.maze[_p + MAZE_SIZE * (i - 1)] {
                            1 => {
                                let _ = &Wall::draw(renderer, (i + 9) as i16);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        fn draw_image_1(renderer: &Renderer, i: &usize, t: char, image: &HtmlImageElement) {
            let mut _p = 100.0;
            if t == 'b' {
                _p = 200.0;
            }
            let _ = renderer.draw_image(
                &image,
                -1.0,
                _p,
                100.0,
                100.0,
                (100 + 100 * i) as f32,
                250.0,
                50.0,
                50.0,
            );
        }
        fn draw_image_2(renderer: &Renderer, i: &usize, t: char, image: &HtmlImageElement) {
            let mut _p = 100.0;
            if t == 'b' {
                _p = 200.0;
            }
            let _ = renderer.draw_image(
                &image,
                0.0,
                _p,
                100.0,
                100.0,
                (90 + 100 * i) as f32,
                230.0,
                60.0,
                60.0,
            );
        }
        fn draw_image_3(renderer: &Renderer, i: &usize, t: char, image: &HtmlImageElement) {
            let mut _p = 100.0;
            if t == 'b' {
                _p = 200.0;
            }
            let _ = renderer.draw_image(
                &image,
                0.0,
                _p,
                100.0,
                100.0,
                (0 + 150 * i) as f32,
                150.0,
                180.0,
                180.0,
            );
        }
        fn draw_goal_1(renderer: &Renderer, i: &usize, image: &HtmlImageElement) {
            let _ = renderer.draw_image(
                &image,
                0.0,
                0.0,
                100.0,
                100.0,
                (40 + 160 * i) as f32,
                320.0,
                50.0,
                50.0,
            );
        }
        fn draw_goal_2(renderer: &Renderer, i: &usize, image: &HtmlImageElement) {
            let _ = renderer.draw_image(
                &image,
                0.0,
                0.0,
                100.0,
                100.0,
                (60 + 120 * i) as f32,
                340.0,
                80.0,
                80.0,
            );
        }
        fn draw_goal_3(renderer: &Renderer, i: &usize, image: &HtmlImageElement) {
            let _ = renderer.draw_image(
                &image,
                0.0,
                0.0,
                100.0,
                100.0,
                (180 * i - 10) as f32,
                340.0,
                130.0,
                130.0,
            );
        }
    }
}
