mod steps;

use cucumber::World;
use steps::SecretsWorld;

fn main() {
    futures::executor::block_on(SecretsWorld::run("tests/features"));
}
