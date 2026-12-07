use nalgebra::{Matrix2, vector};
use serde::{Deserialize, Serialize};

use crate::{
    ball::Ball,
    cartpole::CartPole,
    colliders::{Capsule, ContactInfo, Sphere},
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
                self.resolve_collision(contact_info);
            }
        }
    }

    pub fn resolve_collision(&mut self, contact_info: ContactInfo) {
        let ball = self.ball.as_ref().unwrap();
        let s = contact_info.fractional_position;

        let pos_jacobian = Matrix2::new(
            1.0,
            s * self.cart.pole_length() * f32::cos(self.cart.theta()),
            0.0,
            -s * self.cart.pole_length() * f32::sin(self.cart.theta()),
        );

        let vel_generalized = vector![self.cart.vel(), self.cart.omega()];
        let vel_cartesian = (pos_jacobian * vel_generalized) - ball.vel.xy();

        let normal = -{
            contact_info
                .normal
                .xy()
                .try_normalize(1e-6)
                .unwrap_or(vector![0.0, 0.0])
        };
        let vel_relative = normal.dot(&vel_cartesian);

        if vel_relative >= 0.0 {
            return;
        }

        let mass_mat = Matrix2::new(
            self.cart.cart_mass() + self.cart.tip_mass(),
            self.cart.tip_mass() * self.cart.pole_length() * f32::cos(self.cart.theta()),
            self.cart.tip_mass() * self.cart.pole_length() * f32::cos(self.cart.theta()),
            self.cart.tip_mass() * f32::powi(self.cart.pole_length(), 2),
        );

        let inv_mass_mat = mass_mat.try_inverse().unwrap();

        let restitution = 1.0;

        let generalized_dir = inv_mass_mat * pos_jacobian.transpose() * normal;
        let impulse_magnitude = (-(1.0 + restitution) * vel_relative)
            / (normal.dot(&(pos_jacobian * generalized_dir)) + (1.0 / ball.mass));

        let impulse = generalized_dir * impulse_magnitude;

        println!("Generalized dir {generalized_dir}");
        println!("Impulse magnitude {impulse_magnitude}");
        println!("Impulse {impulse}");

        self.cart.apply_cart_impulse(impulse.x);
        self.cart.apply_tip_impulse(impulse.y);

        self.ball = None;
    }
}
