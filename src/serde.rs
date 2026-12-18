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

#![cfg(feature = "serde")]

pub mod fr {
    use substrate_bn::{arith::U256, Fr};

    use crate::utils::{IntoBytes, IntoU256};

    pub fn serialize<S>(fr: &Fr, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let u256 = fr.into_u256();
        if s.is_human_readable() {
            ethnum::serde::decimal::serialize(&ethnum::U256::from_words(u256.0[1], u256.0[0]), s)
        } else {
            s.serialize_bytes(&u256.into_bytes())
        }
    }

    pub fn deserialize<'de, D>(data: D) -> Result<Fr, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let u256 = if data.is_human_readable() {
            let u256: ethnum::U256 = ethnum::serde::decimal::deserialize(data)?;
            U256([u256.0[0], u256.0[1]])
        } else {
            <[u8; 32] as serde::Deserialize>::deserialize(data).map(IntoU256::into_u256)?
        };
        // Reject non-canonical values (>= r) instead of silently reducing them mod r, as
        // `read_fr` does for proof scalars and `Public` does for public inputs.
        Fr::new(u256).ok_or_else(|| serde::de::Error::custom("Invalid Fr value"))
    }
}

mod fq {
    use substrate_bn::{arith::U256, Fq};

    use crate::utils::{IntoBytes, IntoU256};

    pub fn serialize<S>(fq: &Fq, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let u256 = fq.into_u256();
        if s.is_human_readable() {
            ethnum::serde::decimal::serialize(&ethnum::U256::from_words(u256.0[1], u256.0[0]), s)
        } else {
            s.serialize_bytes(&u256.into_bytes())
        }
    }

    pub fn deserialize<'de, D>(data: D) -> Result<Fq, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let u256 = if data.is_human_readable() {
            let u256: ethnum::U256 = ethnum::serde::decimal::deserialize(data)?;
            U256([u256.0[0], u256.0[1]])
        } else {
            <[u8; 32] as serde::Deserialize>::deserialize(data).map(IntoU256::into_u256)?
        };
        Fq::from_u256(u256).map_err(|_e| serde::de::Error::custom("Invalid Fq value"))
    }
}

/// A big-endian 32-byte word: a decimal string in a human readable format, raw bytes otherwise.
/// It accepts any 256-bit value: range checks belong to the conversion that uses it.
pub mod word {
    pub fn serialize<S>(word: &[u8; 32], s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        if s.is_human_readable() {
            ethnum::serde::decimal::serialize(&ethnum::U256::from_be_bytes(*word), s)
        } else {
            s.serialize_bytes(word)
        }
    }

    pub fn deserialize<'de, D>(data: D) -> Result<[u8; 32], D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        if data.is_human_readable() {
            ethnum::serde::decimal::deserialize(data).map(|u256: ethnum::U256| u256.to_be_bytes())
        } else {
            <[u8; 32] as serde::Deserialize>::deserialize(data)
        }
    }
}

/// Nested arrays of [`word`]s, e.g. `[[u8; 32]; 3]` or `[[[u8; 32]; 2]; 3]`.
pub mod words {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize, Clone, Copy)]
    #[serde(transparent)]
    pub struct Word(#[serde(with = "super::word")] [u8; 32]);

    /// Map between a nested array of words and the same shape of [`Word`]s.
    pub trait Words: Sized {
        type Serde: Serialize + for<'de> Deserialize<'de>;
        fn to_serde(&self) -> Self::Serde;
        fn from_serde(serde: Self::Serde) -> Self;
    }

    impl Words for [u8; 32] {
        type Serde = Word;
        fn to_serde(&self) -> Word {
            Word(*self)
        }
        fn from_serde(serde: Word) -> Self {
            serde.0
        }
    }

    impl<T: Words + Copy, const N: usize> Words for [T; N]
    where
        [T::Serde; N]: Serialize + for<'de> Deserialize<'de>,
    {
        type Serde = [T::Serde; N];
        fn to_serde(&self) -> Self::Serde {
            self.map(|word| word.to_serde())
        }
        fn from_serde(serde: Self::Serde) -> Self {
            serde.map(T::from_serde)
        }
    }

    pub fn serialize<T: Words, S: Serializer>(words: &T, s: S) -> Result<S::Ok, S::Error> {
        words.to_serde().serialize(s)
    }

    pub fn deserialize<'de, T: Words, D: Deserializer<'de>>(data: D) -> Result<T, D::Error> {
        T::Serde::deserialize(data).map(T::from_serde)
    }
}

pub mod g1 {
    use serde::{Deserialize, Serialize};
    use substrate_bn::{AffineG1, Fq, Group, G1};

    #[derive(Serialize, Deserialize)]
    struct G1Serde(
        #[serde(with = "super::fq")] Fq,
        #[serde(with = "super::fq")] Fq,
        #[serde(with = "super::fq")] Fq,
    );

    pub fn serialize<S>(g1: &G1, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        G1Serde(g1.x(), g1.y(), g1.z()).serialize(s)
    }

    fn check_point<'de, D>(point: &G1) -> Result<(), D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let mut check = point.clone();
        check.normalize();
        AffineG1::new(check.x(), check.y())
            .map_err(|_e| serde::de::Error::custom("Invalid G1 point"))?;
        Ok(())
    }

    pub fn deserialize<'de, D>(data: D) -> Result<G1, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let g1 = G1Serde::deserialize(data)?;
        let candidate = G1::new(g1.0, g1.1, g1.2);
        check_point::<D>(&candidate)?;
        Ok(candidate)
    }
}

#[cfg(test)]
mod should {
    use ::serde::Deserialize;
    use pretty_assertions::assert_eq;

    use super::super::*;

    // Just because `json!` macro need `vec!` macro.
    #[cfg(feature = "std")]
    #[test]
    fn serialize_the_valid_json() {
        let vk = VerificationKey::default();

        let serialized = serde_json::to_string(&vk).unwrap();

        let v: serde_json::Value = serde_json::from_str(&serialized).unwrap();
        let expected = serde_json::json!({
        "power": 24,
        "k1": "2",
        "k2": "3",
        "w": "5709868443893258075976348696661355716898495876243883251619397131511003808859",
        "w3": "21888242871839275217838484774961031246154997185409878258781734729429964517155",
        "w4": "21888242871839275217838484774961031246007050428528088939761107053157389710902",
        "w8": "19540430494807482326159819597004422086093766032135589407132600596362845576832",
        "wr": "18200100796661656210024324131237448517259556535315737226009542456080026430510",
        "X_2": [
        [
        "21831381940315734285607113342023901060522397560371972897001948545212302161822",
        "17231025384763736816414546592865244497437017442647097510447326538965263639101"
        ],
        [
        "2388026358213174446665280700919698872609886601280537296205114254867301080648",
        "11507326595632554467052522095592665270651932854513688777769618397986436103170"
        ],
        [
        "1",
        "0"
        ]
        ],
        "C0": [
        "7436841426934271843999872946312645822871802402068881571108027575346498207286",
        "18448034242258174646222819724328439025708531082946938915005051387020977719791",
        "1"
        ]
        });
        assert_eq!(expected, v);
    }

    #[test]
    fn deserialize_the_verification_key_json() {
        let json = r#"
        {
            "protocol": "fflonk",
            "curve": "bn128",
            "nPublic": 1,
            "power": 24,
            "k1": "2",
            "k2": "3",
            "w": "5709868443893258075976348696661355716898495876243883251619397131511003808859",
            "w3": "21888242871839275217838484774961031246154997185409878258781734729429964517155",
            "w4": "21888242871839275217838484774961031246007050428528088939761107053157389710902",
            "w8": "19540430494807482326159819597004422086093766032135589407132600596362845576832",
            "wr": "18200100796661656210024324131237448517259556535315737226009542456080026430510",
            "X_2": [
            [
            "21831381940315734285607113342023901060522397560371972897001948545212302161822",
            "17231025384763736816414546592865244497437017442647097510447326538965263639101"
            ],
            [
            "2388026358213174446665280700919698872609886601280537296205114254867301080648",
            "11507326595632554467052522095592665270651932854513688777769618397986436103170"
            ],
            [
            "1",
            "0"
            ]
            ],
            "C0": [
            "7436841426934271843999872946312645822871802402068881571108027575346498207286",
            "18448034242258174646222819724328439025708531082946938915005051387020977719791",
            "1"
            ]
        }
        "#;
        let vk: VerificationKey = serde_json::from_str(json).unwrap();

        assert_eq!(VerificationKey::default(), vk);
    }

    #[test]
    fn serialize_deserialize_default_key() {
        let vk = VerificationKey::default();
        let json = serde_json::to_string(&vk).unwrap();
        let other = serde_json::from_str(&json).unwrap();

        assert_eq!(vk, other);
    }

    #[test]
    fn serialize_deserialize_in_a_non_human_readable_format() {
        let vk = VerificationKey::default();
        let mut buffer = [0_u8; 600];
        ciborium::into_writer(&vk, buffer.as_mut_slice()).unwrap();
        let other = ciborium::from_reader(buffer.as_slice()).unwrap();
        assert_eq!(vk, other);
    }

    #[derive(Deserialize, Debug)]
    #[allow(dead_code)]
    struct TestFr(#[serde(with = "super::fr")] Fr);

    #[cfg(feature = "std")]
    fn to_fr(value: ethnum::U256) -> Fr {
        Fr::new(substrate_bn::arith::U256(value.0)).unwrap()
    }

    #[cfg(feature = "std")]
    #[rstest::rstest]
    #[case::zero(ethnum::U256::ZERO)]
    #[case::largest_canonical(crate::FR_MODULUS - 1)]
    fn deserialize_a_canonical_fr(#[case] value: ethnum::U256) {
        let json = format!(r#""{value}""#);
        let fr = serde_json::from_str::<TestFr>(&json).unwrap().0;
        assert_eq!(to_fr(value), fr);

        let mut buffer = Vec::new();
        ciborium::into_writer(&value.to_be_bytes(), &mut buffer).unwrap();
        let fr = ciborium::from_reader::<TestFr, _>(buffer.as_slice())
            .unwrap()
            .0;
        assert_eq!(to_fr(value), fr);
    }

    #[cfg(feature = "std")]
    #[rstest::rstest]
    #[case::r(crate::FR_MODULUS)]
    #[case::r_plus_two(crate::FR_MODULUS + 2)]
    #[case::max(ethnum::U256::MAX)]
    fn raise_error_if_try_to_deserialize_a_non_canonical_fr(#[case] value: ethnum::U256) {
        let json = format!(r#""{value}""#);
        let err = serde_json::from_str::<TestFr>(&json).unwrap_err();
        assert!(err.to_string().contains("Invalid Fr value"), "{err}");

        let mut buffer = Vec::new();
        ciborium::into_writer(&value.to_be_bytes(), &mut buffer).unwrap();
        let err = ciborium::from_reader::<TestFr, _>(buffer.as_slice()).unwrap_err();
        assert!(err.to_string().contains("Invalid Fr value"), "{err}");
    }

    #[cfg(feature = "std")]
    /// The verification key is deserialized through `RawVerificationKey`: every check of the
    /// conversion applies, in both formats.
    mod verification_key {
        use super::*;
        use crate::{RawVerificationKey, VerificationKeyError};
        use pretty_assertions::assert_eq;

        /// The BN254 base field order `q`
        const FQ_MODULUS: ethnum::U256 =
            ethnum::uint!("0x30644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d87cfd47");

        fn plus(word: [u8; 32], modulus: ethnum::U256) -> [u8; 32] {
            (ethnum::U256::from_be_bytes(word) + modulus).to_be_bytes()
        }

        fn assert_rejected(raw: RawVerificationKey, expected: VerificationKeyError) {
            let json = serde_json::to_string(&raw).unwrap();
            let err = serde_json::from_str::<VerificationKey>(&json).unwrap_err();
            assert!(err.to_string().contains(&expected.to_string()), "{err}");

            let mut cbor = Vec::new();
            ciborium::into_writer(&raw, &mut cbor).unwrap();
            let err = ciborium::from_reader::<VerificationKey, _>(cbor.as_slice()).unwrap_err();
            assert!(err.to_string().contains(&expected.to_string()), "{err}");
        }

        fn raw() -> RawVerificationKey {
            VerificationKey::default().into()
        }

        #[test]
        fn serialize_as_the_raw_key() {
            let vk = VerificationKey::default();

            assert_eq!(
                serde_json::to_value(vk).unwrap(),
                serde_json::to_value(RawVerificationKey::from(vk)).unwrap()
            );
        }

        #[test]
        fn reject_a_non_canonical_scalar() {
            let mut raw = raw();
            // k1 = 2 + r: same field element, different encoding
            raw.k1 = plus(raw.k1, crate::FR_MODULUS);

            assert_rejected(raw, VerificationKeyError::NotAMemberFr { field: "k1" });
        }

        #[test]
        fn reject_a_non_canonical_coordinate() {
            let mut raw = raw();
            raw.c0[1] = plus(raw.c0[1], FQ_MODULUS);

            assert_rejected(raw, VerificationKeyError::NotAMemberFq { field: "C0" });
        }

        #[test]
        fn reject_an_invalid_g1_point() {
            let mut raw = raw();
            raw.c0[0] = [0; 32];

            assert_rejected(raw, VerificationKeyError::InvalidG1Point { field: "C0" });
        }

        #[test]
        fn reject_an_invalid_g2_point() {
            let mut raw = raw();
            raw.x2[0][0] = [0; 32];

            assert_rejected(raw, VerificationKeyError::InvalidG2Point { field: "X_2" });
        }

        #[test]
        fn reject_a_value_that_does_not_fit_in_256_bits() {
            let mut v = serde_json::to_value(VerificationKey::default()).unwrap();
            v["k1"] = serde_json::Value::String(format!("{}0", ethnum::U256::MAX));

            assert!(serde_json::from_value::<VerificationKey>(v).is_err());
        }
    }

    #[test]
    #[should_panic(expected = "Invalid G1 point")]
    fn raise_error_if_try_to_deserialize_an_invalid_g1_point() {
        let json = r#"["1", "2", "3"]"#;
        #[derive(Deserialize)]
        #[allow(dead_code)]
        struct Test(#[cfg_attr(feature = "serde", serde(with = "super::g1"))] G1);

        serde_json::from_str::<Test>(json).unwrap();
    }
}
