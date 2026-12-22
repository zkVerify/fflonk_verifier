// Copyright 2024, Horizen Labs, Inc.
// Copyright 2021 0KIMS association.
//
// fflonk_verifier is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// fflonk_verifier is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with fflonk_verifier.  If not, see <http://www.gnu.org/licenses/>.

use snafu::Snafu;
use substrate_bn::{arith::U256, AffineG1, AffineG2, Fq, Fq2, Fr, G1, G2};

use crate::{macros::u256, utils::IntoFr};

/// The verification key.
///
/// Its fields are private, so that it can only be built with range-checked values: from bytes
/// through [`RawVerificationKey`] (also what `serde` uses), or as the [`Default`] key.
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(::serde::Serialize, ::serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "RawVerificationKey", into = "RawVerificationKey")
)]
pub struct VerificationKey {
    pub(crate) power: u8,
    pub(crate) k1: Fr,
    pub(crate) k2: Fr,
    pub(crate) w: Fr,
    pub(crate) w3: Fr,
    pub(crate) w4: Fr,
    pub(crate) w8: Fr,
    pub(crate) wr: Fr,
    pub(crate) x2: G2,
    pub(crate) c0: G1,
}

impl Default for VerificationKey {
    fn default() -> Self {
        Self {
            power: 24,
            k1: substrate_bn::arith::U256::from(2).into_fr(),
            k2: substrate_bn::arith::U256::from(3).into_fr(),
            w: u256!("0c9fabc7845d50d2852e2a0371c6441f145e0db82e8326961c25f1e3e32b045b").into_fr(),
            w3: u256!("30644e72e131a029048b6e193fd84104cc37a73fec2bc5e9b8ca0b2d36636f23").into_fr(),
            w4: u256!("30644e72e131a029048b6e193fd841045cea24f6fd736bec231204708f703636").into_fr(),
            w8: u256!("2b337de1c8c14f22ec9b9e2f96afef3652627366f8170a0a948dad4ac1bd5e80").into_fr(),
            wr: u256!("283ce45a2e5b8e4e78f9fbaf5f6a348bfcfaf76dd28e5ca7121b74ef68fdec2e").into_fr(),
            x2: {
                let x2x1 = Fq::from_u256(u256!(
                    "30441fd1b5d3370482c42152a8899027716989a6996c2535bc9f7fee8aaef79e"
                ))
                .expect("X2x1 should be a valid Fq point");
                let x2x2 = Fq::from_u256(u256!(
                    "26186a2d65ee4d2f9c9a5b91f86597d35f192cd120caf7e935d8443d1938e23d"
                ))
                .expect("X2x2 should be a valid Fq point");
                let x2y1 = Fq::from_u256(u256!(
                    "054793348f12c0cf5622c340573cb277586319de359ab9389778f689786b1e48"
                ))
                .expect("X2y1 should be a valid Fq point");
                let x2y2 = Fq::from_u256(u256!(
                    "1970ea81dd6992adfbc571effb03503adbbb6a857f578403c6c40e22d65b3c02"
                ))
                .expect("X2y2 should be a valid Fq point");
                G2::new(Fq2::new(x2x1, x2x2), Fq2::new(x2y1, x2y2), Fq2::one())
            },
            c0: {
                let x = Fq::from_u256(u256!(
                    "10711a639fed66ba6cd6001188b8fe7285cb9bd01afc1f90598223550aa57e36"
                ))
                .expect("C0x should be a valid Fq point");
                let y = Fq::from_u256(u256!(
                    "28c937a4cb758326763015d30fff3568f5cbed932cdc7c411a435d3de04549ef"
                ))
                .expect("C0y should be a valid Fq point");
                G1::new(x, y, Fq::one())
            },
        }
    }
}

/// A verification key as raw big-endian 32-byte words, as found in a serialized key.
///
/// It is the only way to build a [`VerificationKey`] from untrusted bytes. Each scalar must be a
/// canonical `Fr` element (< r) and each coordinate a canonical `Fq` element (< q); nothing is
/// silently reduced. Points are Jacobian triples, but `z` must be 1: any other `z` would be
/// another encoding of the same point (or, with `z = 0`, of the point at infinity). Without
/// this, `v` and
/// `v + r` would be one key to the verifier but two different byte strings, and so two different
/// key hashes to anyone that hashes the encoding.
///
/// With the `serde` feature it reads and writes the circom json format (decimal strings), or raw
/// bytes in a non human readable format; it doesn't check anything until converted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(::serde::Serialize, ::serde::Deserialize))]
pub struct RawVerificationKey {
    pub power: u8,
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::word"))]
    pub k1: [u8; 32],
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::word"))]
    pub k2: [u8; 32],
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::word"))]
    pub w: [u8; 32],
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::word"))]
    pub w3: [u8; 32],
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::word"))]
    pub w4: [u8; 32],
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::word"))]
    pub w8: [u8; 32],
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::word"))]
    pub wr: [u8; 32],
    /// Jacobian `[x, y, z]`, each coordinate as `[real, imaginary]`; `z` must be 1.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::words", rename = "X_2"))]
    pub x2: [[[u8; 32]; 2]; 3],
    /// Jacobian `[x, y, z]`; `z` must be 1.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::words", rename = "C0"))]
    pub c0: [[u8; 32]; 3],
}

/// Verification key conversion error
#[derive(Snafu, Debug, PartialEq, Eq)]
pub enum VerificationKeyError {
    /// A scalar is not a canonical `Fr` element (>= r)
    #[snafu(display("Verification key {field} is not a canonical Fr element"))]
    NotAMemberFr { field: &'static str },
    /// A coordinate is not a canonical `Fq` element (>= q)
    #[snafu(display("A coordinate of verification key {field} is not a canonical Fq element"))]
    NotAMemberFq { field: &'static str },
    /// The point's `z` coordinate is not 1
    #[snafu(display("Verification key {field} is not in affine form (z != 1)"))]
    NotAffine { field: &'static str },
    /// The point is not a valid G1 point
    #[snafu(display("Verification key {field} is not a valid G1 point"))]
    InvalidG1Point { field: &'static str },
    /// The point is not a valid G2 point
    #[snafu(display("Verification key {field} is not a valid G2 point"))]
    InvalidG2Point { field: &'static str },
}

fn read_fr(field: &'static str, data: &[u8; 32]) -> Result<Fr, VerificationKeyError> {
    let value = U256::from_slice(data).expect("Slice length is fixed. qed");
    Fr::new(value).ok_or(VerificationKeyError::NotAMemberFr { field })
}

fn read_fq(field: &'static str, data: &[u8; 32]) -> Result<Fq, VerificationKeyError> {
    Fq::from_slice(data).map_err(|_| VerificationKeyError::NotAMemberFq { field })
}

fn read_fq2(
    field: &'static str,
    [real, imaginary]: &[[u8; 32]; 2],
) -> Result<Fq2, VerificationKeyError> {
    Ok(Fq2::new(read_fq(field, real)?, read_fq(field, imaginary)?))
}

const X2: &str = "X_2";
const C0: &str = "C0";

impl RawVerificationKey {
    fn read_x2(&self) -> Result<G2, VerificationKeyError> {
        let [x, y, z] = &self.x2;
        let (x, y) = (read_fq2(X2, x)?, read_fq2(X2, y)?);
        if read_fq2(X2, z)? != Fq2::one() {
            return Err(VerificationKeyError::NotAffine { field: X2 });
        }
        Ok(G2::new(x, y, Fq2::one()))
    }

    fn read_c0(&self) -> Result<G1, VerificationKeyError> {
        let [x, y, z] = &self.c0;
        let (x, y) = (read_fq(C0, x)?, read_fq(C0, y)?);
        if read_fq(C0, z)? != Fq::one() {
            return Err(VerificationKeyError::NotAffine { field: C0 });
        }
        Ok(G1::new(x, y, Fq::one()))
    }

    fn with_points(&self, x2: G2, c0: G1) -> Result<VerificationKey, VerificationKeyError> {
        Ok(VerificationKey {
            power: self.power,
            k1: read_fr("k1", &self.k1)?,
            k2: read_fr("k2", &self.k2)?,
            w: read_fr("w", &self.w)?,
            w3: read_fr("w3", &self.w3)?,
            w4: read_fr("w4", &self.w4)?,
            w8: read_fr("w8", &self.w8)?,
            wr: read_fr("wr", &self.wr)?,
            x2,
            c0,
        })
    }
}

impl TryFrom<RawVerificationKey> for VerificationKey {
    type Error = VerificationKeyError;

    /// Full validation: canonical encodings, affine points (`z = 1`), and both points on their
    /// curve (G2 also in its subgroup). Use it when a key is first accepted, e.g. on
    /// registration.
    fn try_from(raw: RawVerificationKey) -> Result<Self, Self::Error> {
        let x2 = raw.read_x2()?;
        AffineG2::new(x2.x(), x2.y())
            .map_err(|_| VerificationKeyError::InvalidG2Point { field: X2 })?;

        let c0 = raw.read_c0()?;
        AffineG1::new(c0.x(), c0.y())
            .map_err(|_| VerificationKeyError::InvalidG1Point { field: C0 })?;

        raw.with_points(x2, c0)
    }
}

impl VerificationKey {
    /// Convert a key that already passed [`TryFrom<RawVerificationKey>`] once, skipping the costly
    /// curve and subgroup checks of the points but still rejecting any scalar >= r, coordinate
    /// >= q or point with `z != 1`.
    ///
    /// Do not use it on a key that was never fully validated.
    pub fn try_from_validated(raw: &RawVerificationKey) -> Result<Self, VerificationKeyError> {
        raw.with_points(raw.read_x2()?, raw.read_c0()?)
    }
}

fn fr_bytes(fr: Fr) -> [u8; 32] {
    let mut out = [0; 32];
    fr.into_u256()
        .to_big_endian(&mut out)
        .expect("Slice length is fixed. qed");
    out
}

fn fq_bytes(fq: Fq) -> [u8; 32] {
    let mut out = [0; 32];
    fq.to_big_endian(&mut out)
        .expect("Slice length is fixed. qed");
    out
}

fn fq2_bytes(fq2: Fq2) -> [[u8; 32]; 2] {
    [fq_bytes(fq2.real()), fq_bytes(fq2.imaginary())]
}

impl From<&VerificationKey> for RawVerificationKey {
    fn from(vk: &VerificationKey) -> Self {
        Self {
            power: vk.power,
            k1: fr_bytes(vk.k1),
            k2: fr_bytes(vk.k2),
            w: fr_bytes(vk.w),
            w3: fr_bytes(vk.w3),
            w4: fr_bytes(vk.w4),
            w8: fr_bytes(vk.w8),
            wr: fr_bytes(vk.wr),
            x2: [
                fq2_bytes(vk.x2.x()),
                fq2_bytes(vk.x2.y()),
                fq2_bytes(vk.x2.z()),
            ],
            c0: [
                fq_bytes(vk.c0.x()),
                fq_bytes(vk.c0.y()),
                fq_bytes(vk.c0.z()),
            ],
        }
    }
}

impl From<VerificationKey> for RawVerificationKey {
    fn from(vk: VerificationKey) -> Self {
        (&vk).into()
    }
}

#[cfg(test)]
mod should {
    // `rstest`'s `#[values]` expands to `std` paths, also in a `no_std` test build.
    extern crate std;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    use super::*;
    use crate::FR_MODULUS;

    /// The BN254 base field order `q`
    const FQ_MODULUS: ethnum::U256 =
        ethnum::uint!("0x30644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d87cfd47");

    fn raw() -> RawVerificationKey {
        VerificationKey::default().into()
    }

    fn plus(word: &[u8; 32], modulus: ethnum::U256) -> [u8; 32] {
        (ethnum::U256::from_be_bytes(*word) + modulus).to_be_bytes()
    }

    type Convert = fn(RawVerificationKey) -> Result<VerificationKey, VerificationKeyError>;

    fn checked(raw: RawVerificationKey) -> Result<VerificationKey, VerificationKeyError> {
        raw.try_into()
    }

    fn validated(raw: RawVerificationKey) -> Result<VerificationKey, VerificationKeyError> {
        VerificationKey::try_from_validated(&raw)
    }

    #[rstest]
    fn round_trip_the_default_key(#[values(checked, validated)] convert: Convert) {
        assert_eq!(VerificationKey::default(), convert(raw()).unwrap());
    }

    fn scalar<'a>(raw: &'a mut RawVerificationKey, field: &str) -> &'a mut [u8; 32] {
        match field {
            "k1" => &mut raw.k1,
            "k2" => &mut raw.k2,
            "w" => &mut raw.w,
            "w3" => &mut raw.w3,
            "w4" => &mut raw.w4,
            "w8" => &mut raw.w8,
            "wr" => &mut raw.wr,
            _ => unreachable!(),
        }
    }

    #[rstest]
    fn reject_a_scalar_plus_r(
        #[values("k1", "k2", "w", "w3", "w4", "w8", "wr")] field: &'static str,
        #[values(checked, validated)] convert: Convert,
    ) {
        let mut raw = raw();
        let word = scalar(&mut raw, field);
        *word = plus(word, FR_MODULUS);

        assert_eq!(
            Err(VerificationKeyError::NotAMemberFr { field }),
            convert(raw)
        );
    }

    #[rstest]
    #[case::r(FR_MODULUS)]
    #[case::max(ethnum::U256::MAX)]
    fn reject_a_scalar_out_of_range(
        #[case] value: ethnum::U256,
        #[values(checked, validated)] convert: Convert,
    ) {
        let mut raw = raw();
        raw.k1 = value.to_be_bytes();

        assert_eq!(
            Err(VerificationKeyError::NotAMemberFr { field: "k1" }),
            convert(raw)
        );
    }

    #[rstest]
    fn accept_the_largest_canonical_scalar(#[values(checked, validated)] convert: Convert) {
        let mut raw = raw();
        raw.k1 = (FR_MODULUS - 1).to_be_bytes();

        assert_eq!(
            (FR_MODULUS - 1).to_be_bytes(),
            fr_bytes(convert(raw).unwrap().k1)
        );
    }

    #[rstest]
    fn reject_a_c0_coordinate_plus_q(#[values(checked, validated)] convert: Convert) {
        let mut raw = raw();
        raw.c0[0] = plus(&raw.c0[0], FQ_MODULUS);

        assert_eq!(
            Err(VerificationKeyError::NotAMemberFq { field: C0 }),
            convert(raw)
        );
    }

    #[rstest]
    fn reject_a_x2_coordinate_plus_q(#[values(checked, validated)] convert: Convert) {
        let mut raw = raw();
        raw.x2[1][1] = plus(&raw.x2[1][1], FQ_MODULUS);

        assert_eq!(
            Err(VerificationKeyError::NotAMemberFq { field: X2 }),
            convert(raw)
        );
    }

    #[rstest]
    #[case::zero(Fq::zero())]
    #[case::two(Fq::one() + Fq::one())]
    fn reject_a_c0_not_in_affine_form(
        #[case] z: Fq,
        #[values(checked, validated)] convert: Convert,
    ) {
        let mut raw = raw();
        raw.c0[2] = fq_bytes(z);

        assert_eq!(
            Err(VerificationKeyError::NotAffine { field: C0 }),
            convert(raw)
        );
    }

    #[test]
    fn reject_a_c0_rescaled_to_another_jacobian_encoding() {
        // (l^2 x, l^3 y, l) is the same point as (x, y, 1)
        let vk = VerificationKey::default();
        let l = Fq::one() + Fq::one();
        let mut raw = raw();
        raw.c0 = [
            fq_bytes(vk.c0.x() * l * l),
            fq_bytes(vk.c0.y() * l * l * l),
            fq_bytes(l),
        ];

        assert_eq!(
            Err(VerificationKeyError::NotAffine { field: C0 }),
            checked(raw)
        );
    }

    #[rstest]
    #[case::zero([[0; 32]; 2])]
    #[case::imaginary_one([[0; 32], fq_bytes(Fq::one())])]
    #[case::one_plus_i(fq2_bytes(Fq2::new(Fq::one(), Fq::one())))]
    fn reject_a_x2_not_in_affine_form(
        #[case] z: [[u8; 32]; 2],
        #[values(checked, validated)] convert: Convert,
    ) {
        let mut raw = raw();
        raw.x2[2] = z;

        assert_eq!(
            Err(VerificationKeyError::NotAffine { field: X2 }),
            convert(raw)
        );
    }

    #[test]
    fn reject_a_c0_not_on_the_curve() {
        let mut raw = raw();
        raw.c0[0] = [0; 32];

        assert_eq!(
            Err(VerificationKeyError::InvalidG1Point { field: C0 }),
            checked(raw)
        );
    }

    #[test]
    fn reject_a_x2_not_on_the_curve() {
        let mut raw = raw();
        raw.x2[0][0] = [0; 32];

        assert_eq!(
            Err(VerificationKeyError::InvalidG2Point { field: X2 }),
            checked(raw)
        );
    }
}
