use framex::{load, point, BeamProperties, Frame, FrameError};

fn main() -> Result<(), FrameError> {
    let length: f64 = 3.0;
    let force = 2_000.0;
    let section = BeamProperties {
        elastic_modulus: 200e9,
        area: 0.01,
        inertia: 8e-6,
    };

    let mut frame = Frame::new();
    let base = frame.add_fixed_joint(point(0.0, 0.0))?;
    let tip = frame.add_joint(point(length, 0.0))?;
    frame.add_member(base, tip, section)?;
    frame.set_load(tip, load(0.0, -force, 0.0))?;
    frame.evaluate()?;

    let tip_y = frame.joint_displacement(tip).unwrap()[1];
    let base_moment = frame.joint_reaction(base).unwrap()[2];
    let expected_y = -force * length.powi(3) / (3.0 * section.elastic_modulus * section.inertia);
    assert!((tip_y - expected_y).abs() < 1e-12);
    assert!((base_moment - force * length).abs() < 1e-8);
    println!(
        "Tip vertical displacement {:.2} mm, base moment {base_moment:.0} N·m",
        1_000.0 * tip_y
    );
    Ok(())
}
