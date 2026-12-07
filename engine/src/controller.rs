use crate::cartpole::CartPole;

pub trait Controller {
    fn update_controller(&self, cart: &mut CartPole);
}

pub struct DoublePD {}

impl Controller for DoublePD {
    fn update_controller(&self, cart: &mut CartPole) {
        let position_gain = {
            let error = cart.pos();
            let der_error = cart.vel();

            let p = 0.3;
            let d = 0.5;

            p * error + d * der_error
        };

        let angle_gain = {
            let error = cart.theta();
            let der_error = cart.omega();

            let p = 30.0;
            let d = 5.0;

            -p * error - d * der_error
        };

        cart.set_cart_force(position_gain + angle_gain);
    }
}
