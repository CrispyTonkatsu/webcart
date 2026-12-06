use serde::{Deserialize, Serialize};

use crate::{
    ball::Ball,
    cartpole::CartPole,
    colliders::{Capsule, Sphere},
    simulatable::Simulatable,
};

#[derive(Serialize, Deserialize)]
pub struct Engine {
    pub cart: CartPole,
    pub ball: Option<Ball>,
}

impl Engine {
    pub fn add_ball(&mut self, ball: Ball) {
        self.ball = Some(ball);
    }

    pub fn update(&mut self, delta_time: f32) {
        // Updating the cart as regular
        self.cart.update(delta_time);

        if let Some(ball) = &mut self.ball {
            ball.update(delta_time);

            let capsule = Capsule {
                radius: self.cart.pole_radius(),
                start: self.cart.cart_pos(),
                end: self.cart.tip_pos(),
            };

            let sphere = Sphere {
                radius: ball.radius,
                position: ball.pos,
            };

            if let Some(contact_info) = capsule.check_collision(&sphere) {
                println!("Contact position {}", contact_info.fractional_position);
            }
        }
    }
}
