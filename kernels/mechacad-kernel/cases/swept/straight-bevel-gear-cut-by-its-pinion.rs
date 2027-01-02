{
    use mechacad_kernel::ops::wire::{ConicalBlank, RollingTool};
    use std::f64::consts::PI;
    let h = 15. * 5f64.sqrt();
    let [r,z] = [2.,1.].map(|x|x/5f64.sqrt());
    let side = |u:f64, v:f64, w:f64| [u*r-v*z,w,u*z+v*r];
    let left = -PI/(2.*h);
    let slope = 20f64.to_radians().tan();
    let sides = [side(-2.5/h,1.,0.),side(-2.5/h,-1.,0.),
        side(left,slope,1.),side(left,slope,-1.)];
    let tool = RollingTool {sides:&sides, reach:[h-12.,h+2.], ratio:0.5, travel:[-PI/3., PI/3.]};
    ConicalBlank {pitch:[r,0.,z],stations:[h-10.,h],slope:-2./h,bore:6.}.cut(tool,_input)
}
