//! A colour value that carries its colour space in its type.
//!
//! The spec's colour contract (§7.6 rule 2) says no untagged colour values cross a seam.
//! [`Colour`] is that tagged value: the space `S` is part of the type, so two colours in
//! different spaces cannot be mixed by accident. Moving between spaces needs an explicit
//! [`Colour::convert`].
//!
//! The space is a zero-sized marker such as [`SRgb`](crate::space::SRgb), so `Colour` has
//! the same size as its channel array.

use crate::space::ColourSpace;

/// `N` channel values in colour space `S`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour<S, const N: usize> {
    space: S,
    channels: [f32; N],
}

/// An sRGB colour (gamma-encoded, `[0, 1]` for in-gamut values).
pub type SrgbColour = Colour<crate::space::SRgb, 3>;

impl<S: ColourSpace<N>, const N: usize> Colour<S, N> {
    /// A colour in `space` with the given channel values, taken as-is.
    pub fn new(space: S, channels: [f32; N]) -> Self {
        Self { space, channels }
    }

    /// The channel values, in the order of this colour's space.
    pub fn channels(&self) -> [f32; N] {
        self.channels
    }

    /// The colour space marker.
    pub fn space(&self) -> &S {
        &self.space
    }

    /// The colour as CIE XYZ (D65-relative, `Y = 1` for white).
    pub fn to_xyz(&self) -> [f32; 3] {
        self.space.to_xyz(self.channels)
    }

    /// The same colour expressed in `target`. Out-of-gamut results are not clamped.
    pub fn convert<T: ColourSpace<M>, const M: usize>(&self, target: T) -> Colour<T, M> {
        let channels = target.from_xyz(self.to_xyz());
        Colour::new(target, channels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::{LinearSRgb, Oklab, SRgb};

    #[test]
    fn colour_has_no_more_storage_than_its_channels() {
        assert_eq!(
            core::mem::size_of::<SrgbColour>(),
            core::mem::size_of::<[f32; 3]>()
        );
    }

    #[test]
    fn conversion_matches_the_space_functions_it_wraps() {
        let orange = Colour::new(SRgb, [1.0, 0.5, 0.0]);
        let via_colour = orange.convert(Oklab).channels();
        let direct = Oklab.from_xyz(SRgb.to_xyz([1.0, 0.5, 0.0]));
        assert_eq!(via_colour, direct);
        assert!((via_colour[0] - 0.7312).abs() < 1e-3);
    }

    #[test]
    fn srgb_round_trips_through_linear_light() {
        let c = Colour::new(SRgb, [0.25, 0.5, 0.75]);
        let back = c.convert(LinearSRgb).convert(SRgb).channels();
        for (got, want) in back.iter().zip([0.25f32, 0.5, 0.75]) {
            assert!((got - want).abs() < 1e-5, "{got} vs {want}");
        }
    }

    #[test]
    fn conversion_keeps_the_chosen_target_space() {
        let linear = Colour::new(SRgb, [0.5, 0.5, 0.5]).convert(LinearSRgb);
        assert_eq!(linear.space(), &LinearSRgb);
    }
}
