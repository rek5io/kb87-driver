use kb87_driver::Kbd87bDriver;
use kb87_driver::effects::*;

#[doc(hidden)]
fn main() {
    let driver = Kbd87bDriver::new().unwrap();

    driver
        .set_effect(EffectMode::Wave {
            angle: Angle::A0,
            rate: Rate::Mode3,
            brightness: Brightness::Mode3,
            color: Color::Multi,
        })
        .unwrap();

    //driver.set_effect(EffectMode::Cycle { rate: Rate::Mode5, brightness: Brightness::Mode4 }).unwrap();
    //driver.set_effect(EffectMode::Random { rate: Rate::Mode5, brightness: Brightness::Mode4 }).unwrap();
    //driver.set_effect(EffectMode::Breathing { rate: Rate::Mode5, brightness: Brightness::Mode4 }).unwrap();
    //driver.set_effect(EffectMode::FootPrint { rate: Rate::Mode5, brightness: Brightness::Mode4, color: Color::Single { r: 255, g: 0, b: 255 } }).unwrap();
    //driver.set_effect(EffectMode::Solid { brightness: Brightness::Mode4, r: 255, g: 0, b: 255 }).unwrap();
    //driver.set_effect(EffectMode::Spiral { direction: true, rate: Rate::Mode5, brightness: Brightness::Mode4 }).unwrap();
    //driver.set_effect(EffectMode::Star { rate: Rate::Mode5, brightness: Brightness::Mode4 }).unwrap();
    //driver.set_effect(EffectMode::River { brightness: Brightness::Mode4, color: Color::Multi }).unwrap();
    //driver.set_effect(EffectMode::Ripples { brightness: Brightness::Mode4, color: Color::Multi }).unwrap();
    //driver.set_effect(EffectMode::Trigger { rate: Rate::Mode5, brightness: Brightness::Mode4, color: Color::Multi }).unwrap();
    //driver.set_effect(EffectMode::Discharge { rate: Rate::Mode5, brightness: Brightness::Mode4, color: Color::Multi }).unwrap();
    //driver.set_effect(EffectMode::SineWave { rate: Rate::Mode5, brightness: Brightness::Mode4, color: Color::Multi }).unwrap();
    //driver.set_effect(EffectMode::Rain { rate: Rate::Mode5, brightness: Brightness::Mode4, color: Color::Multi }).unwrap();
    //driver.set_effect(EffectMode::Wave { angle: Angle::A0, rate: Rate::Mode4, brightness: Brightness::Mode4, color: Color::Single { r: 255, g: 0, b: 255 } }).unwrap();
    //driver.set_effect(EffectMode::Custom { keys: std::collections::BTreeSet::new(), r: 255, g: 0, b: 255 }).unwrap();
}
