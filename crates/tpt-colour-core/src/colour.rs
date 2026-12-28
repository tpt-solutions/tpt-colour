//! A colour value that carries its colour space in its type.
//!
//! The spec's colour contract (§7.6 rule 2) says no untagged colour values cross a seam.
//! [`Colour`] is that tagged value: the space `S` is part of the type, so two colours in
//! different spaces cannot be mixed by accident. Moving between spaces needs an explicit
//! [`Colour::convert`].
//!
//! The space is a zero-sized marker such as [`SRgb`](crate::space::SRgb), so `Colour` has
//! the same size as its channel array.

use crate::space::{ColourSpace, SRgb};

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

/// A straight-alpha sRGB colour: gamma-encoded channels and alpha, all in `[0, 1]` for
/// in-gamut values. Channels are not premultiplied. The space is sRGB by type. Use
/// [`Srgba::colour`] to get the tagged channel value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Srgba {
    /// Red, gamma-encoded.
    pub r: f32,
    /// Green, gamma-encoded.
    pub g: f32,
    /// Blue, gamma-encoded.
    pub b: f32,
    /// Alpha, `0` transparent to `1` opaque.
    pub a: f32,
}

impl Srgba {
    /// Fully transparent black.
    pub const TRANSPARENT: Srgba = Srgba::rgba(0.0, 0.0, 0.0, 0.0);
    /// Opaque black.
    pub const BLACK: Srgba = Srgba::rgb(0.0, 0.0, 0.0);
    /// Opaque white.
    pub const WHITE: Srgba = Srgba::rgb(1.0, 1.0, 1.0);

    /// Builds a colour from channels and alpha.
    #[must_use]
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Srgba { r, g, b, a }
    }

    /// Builds an opaque colour from channels.
    #[must_use]
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Srgba::rgba(r, g, b, 1.0)
    }

    /// The same colour with alpha replaced.
    #[must_use]
    pub const fn with_alpha(self, a: f32) -> Self {
        Srgba { a, ..self }
    }

    /// The channels as a tagged sRGB value, without alpha.
    #[must_use]
    pub fn colour(&self) -> SrgbColour {
        Colour::new(SRgb, [self.r, self.g, self.b])
    }

    /// Adds alpha to a tagged sRGB value.
    #[must_use]
    pub fn from_colour(colour: SrgbColour, alpha: f32) -> Self {
        let [r, g, b] = colour.channels();
        Srgba::rgba(r, g, b, alpha)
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

    #[test]
    fn srgba_keeps_straight_alpha_and_exposes_the_tagged_channels() {
        let c = Srgba::rgba(0.2, 0.4, 0.6, 0.5);
        assert_eq!(c.a, 0.5, "alpha is not premultiplied into the channels");
        assert_eq!(c.colour().channels(), [0.2, 0.4, 0.6]);
        assert_eq!(Srgba::from_colour(c.colour(), 0.5), c);
        assert_eq!(Srgba::rgb(1.0, 1.0, 1.0).a, 1.0);
        assert_eq!(Srgba::WHITE.with_alpha(0.25).a, 0.25);
        assert_eq!(Srgba::TRANSPARENT.a, 0.0);
    }
}
