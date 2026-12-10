//! ML-DSA `SigningKey` and `ExpandedSigningKey`.
//!
//! These types implement signature generation.

use crate::{
    B32, B64, ExpandedSigningKeyBytes, MlDsaParams, MuBuilder, Seed, Signature, VerifyingKey,
    algebra::{AlgebraExt, NttMatrix, NttVector, Vector},
    crypto::H,
    hint::Hint,
    ntt::{Ntt, NttInverse},
    param::{SamplingSize, SpecQ},
    sampling::{expand_a, expand_mask, expand_s, sample_in_ball},
};
use common::{KeyExport, KeyInit, KeySizeUser, typenum::U32};
use core::{
    fmt,
    ops::{Deref, DerefMut},
};
use ctutils::{Choice, CtEq};
use hybrid_array::typenum::Unsigned;
use module_lattice::MaybeBox;
use shake::Shake256;
use signature::{DigestSigner, Error, MultipartSigner, Signer};

#[cfg(feature = "rand_core")]
use {
    common::Generate,
    signature::{
        RandomizedDigestSigner, RandomizedMultipartSigner, RandomizedSigner,
        rand_core::{TryCryptoRng, TryRng},
    },
};

#[cfg(feature = "zeroize")]
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// Scope-bound owner for secret-derived temporaries. It intentionally exposes
/// only shared access and cannot be cloned, copied, or formatted.
#[allow(missing_debug_implementations)]
#[cfg(feature = "zeroize")]
struct ScopedSecret<T: Zeroize>(Zeroizing<T>);

#[allow(missing_debug_implementations)]
#[cfg(not(feature = "zeroize"))]
struct ScopedSecret<T>(T);

#[cfg(feature = "zeroize")]
impl<T: Zeroize> ScopedSecret<T> {
    fn new(value: T) -> Self {
        Self(Zeroizing::new(value))
    }
}

#[cfg(not(feature = "zeroize"))]
impl<T> ScopedSecret<T> {
    fn new(value: T) -> Self {
        Self(value)
    }
}

#[cfg(feature = "zeroize")]
impl<T: Zeroize> Deref for ScopedSecret<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "zeroize")]
impl<T: Zeroize> DerefMut for ScopedSecret<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(feature = "zeroize")]
impl<T: Zeroize> Drop for ScopedSecret<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        SECRET_SCOPE_DROP_COUNT.fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(not(feature = "zeroize"))]
impl<T> Deref for ScopedSecret<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(not(feature = "zeroize"))]
impl<T> DerefMut for ScopedSecret<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(not(feature = "zeroize"))]
impl<T> Drop for ScopedSecret<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        SECRET_SCOPE_DROP_COUNT.fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
use core::sync::atomic::{AtomicUsize, Ordering};

#[cfg(test)]
static FIRST_REJECTION_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
static SECOND_REJECTION_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
static SUCCESS_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
static SECRET_SCOPE_DROP_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Return the FIPS 204 rejection-sampling nonce-block starts which can be
/// consumed without overflowing the two-byte `kappa + r` encoding.
fn rejection_kappas(block_width: usize) -> Result<impl Iterator<Item = u16>, Error> {
    let block_width_u16 = u16::try_from(block_width).map_err(|_| Error::new())?;
    let final_offset = block_width_u16.checked_sub(1).ok_or_else(Error::new)?;
    let last_start = u16::MAX.checked_sub(final_offset).ok_or_else(Error::new)?;

    Ok((0..=last_start).step_by(block_width))
}

/// Map complete rejection-sampling exhaustion to the same opaque error used
/// by the public fallible signing surfaces.
fn first_accepted<I, T, F>(mut kappas: I, mut attempt: F) -> Result<T, Error>
where
    I: Iterator<Item = u16>,
    F: FnMut(u16) -> Option<T>,
{
    kappas.find_map(&mut attempt).ok_or_else(Error::new)
}

/// ML-DSA signing key (i.e. private/secret key).
///
/// This type is initialized through a [`Seed`], and can be used to generate ML-DSA signatures.
#[derive(Clone)]
pub struct SigningKey<P: MlDsaParams> {
    /// The expanded form of the signing key.
    expanded_key: MaybeBox<ExpandedSigningKey<P>>,

    /// The seed this signing key was derived from
    seed: MaybeBox<Seed>,

    /// When the `alloc` feature is available, precompute the [`VerifyingKey`].
    #[cfg(feature = "alloc")]
    verifying_key: VerifyingKey<P>,
}

impl<P: MlDsaParams> SigningKey<P> {
    /// Deterministically generate a signing key pair from the specified [`Seed`].
    ///
    /// This method reflects the `ML-DSA.KeyGen_internal` algorithm from FIPS 204 (Algorithm 6).
    #[must_use]
    pub fn from_seed(xi: &Seed) -> Self {
        // Derive seeds
        let mut h = H::default()
            .absorb(xi)
            .absorb(&[P::K::U8])
            .absorb(&[P::L::U8]);

        let rho: B32 = h.squeeze_new();
        let rhop = ScopedSecret::new(h.squeeze_new::<hybrid_array::typenum::U64>());
        let K = ScopedSecret::new(h.squeeze_new::<U32>());

        // Sample private key components
        let A_hat = expand_a::<P::K, P::L>(&rho);
        let s1 = ScopedSecret::new(expand_s::<P::L>(&rhop, P::Eta::ETA, 0));
        let s2 = ScopedSecret::new(expand_s::<P::K>(&rhop, P::Eta::ETA, P::L::USIZE));

        // Compute derived values
        let s1_hat = ScopedSecret::new(s1.ntt());
        let As1_hat = ScopedSecret::new(&A_hat * &*s1_hat);
        let As1 = ScopedSecret::new(As1_hat.ntt_inverse());
        let t = ScopedSecret::new(&*As1 + &*s2);

        // Compress and encode
        let (t1, t0) = t.power2round();
        let t0 = ScopedSecret::new(t0);

        let enc = VerifyingKey::<P>::encode_internal(&rho, &t1);
        let tr: B64 = H::default().absorb(&enc).squeeze_new();
        let expanded_key = ExpandedSigningKey::new(
            rho,
            K.clone(),
            tr,
            s1.clone(),
            s2.clone(),
            t0.clone(),
            A_hat,
        );

        #[cfg(feature = "alloc")]
        let verifying_key = expanded_key.verifying_key();

        SigningKey {
            expanded_key: MaybeBox::new(expanded_key),
            seed: MaybeBox::new(xi.clone()),
            #[cfg(feature = "alloc")]
            verifying_key,
        }
    }

    /// Borrow the [`Seed`] value: 32-bytes which can be used to reconstruct the [`SigningKey`].
    ///
    /// <div class="warning">
    /// <b>Warning</b>
    ///
    /// This value is key material. Please treat it with care.
    /// </div>
    #[inline]
    #[must_use]
    pub fn as_seed(&self) -> &Seed {
        &self.seed
    }

    /// Serialize the [`Seed`] value: 32-bytes which can be used to reconstruct the [`SigningKey`].
    ///
    /// <div class="warning">
    /// <b>Warning</b>
    ///
    /// This value is key material. Please treat it with care.
    /// </div>
    #[inline]
    #[must_use]
    pub fn to_seed(&self) -> Seed {
        *self.seed
    }

    /// The expanded form of the signing key.
    #[doc(hidden)]
    #[must_use]
    pub fn expanded_key(&self) -> &ExpandedSigningKey<P> {
        &self.expanded_key
    }
}

impl<P: MlDsaParams> KeySizeUser for SigningKey<P> {
    type KeySize = U32;
}

impl<P: MlDsaParams> KeyInit for SigningKey<P> {
    fn new(seed: &Seed) -> Self {
        Self::from_seed(seed)
    }
}

impl<P: MlDsaParams> KeyExport for SigningKey<P> {
    fn to_bytes(&self) -> Seed {
        self.to_seed()
    }
}

/// Algorithm 1: `ML-DSA.KeyGen()`.
#[cfg(feature = "rand_core")]
impl<P: MlDsaParams> Generate for SigningKey<P> {
    fn try_generate_from_rng<R: TryCryptoRng + ?Sized>(rng: &mut R) -> Result<Self, R::Error> {
        // Establish the scope-bound zeroizing owner before any fallible fill so
        // a partially written seed is cleaned on every RNG error path.
        let mut seed = ScopedSecret::new(Seed::default());
        TryRng::try_fill_bytes(rng, &mut seed)?;
        Ok(Self::from_seed(&seed))
    }
}

impl<P: MlDsaParams> fmt::Debug for SigningKey<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SigningKey").finish_non_exhaustive()
    }
}

// NOTE: when the `alloc` feature is enabled, we receive a blanket impl of `Keypair` via the impl
// of the `KeypairRef` trait which simply clones the precomputed verifying key, providing equivalent
// functionality and thus this is actually still an additive use of features.
#[cfg(not(feature = "alloc"))]
impl<P: MlDsaParams> signature::Keypair for SigningKey<P> {
    type VerifyingKey = VerifyingKey<P>;
    fn verifying_key(&self) -> VerifyingKey<P> {
        self.expanded_key.verifying_key()
    }
}

#[cfg(feature = "alloc")]
impl<P: MlDsaParams> AsRef<VerifyingKey<P>> for SigningKey<P> {
    fn as_ref(&self) -> &VerifyingKey<P> {
        &self.verifying_key
    }
}

#[cfg(feature = "alloc")]
impl<P: MlDsaParams> signature::KeypairRef for SigningKey<P> {
    type VerifyingKey = VerifyingKey<P>;
}

/// The `Signer` implementation for `SigningKey` uses the optional deterministic variant of ML-DSA, and
/// only supports signing with an empty context string.
impl<P: MlDsaParams> Signer<Signature<P>> for SigningKey<P> {
    fn try_sign(&self, msg: &[u8]) -> Result<Signature<P>, Error> {
        self.try_multipart_sign(&[msg])
    }
}

/// The `Signer` implementation for `SigningKey` uses the optional deterministic variant of ML-DSA, and
/// only supports signing with an empty context string.
impl<P: MlDsaParams> MultipartSigner<Signature<P>> for SigningKey<P> {
    fn try_multipart_sign(&self, msg: &[&[u8]]) -> Result<Signature<P>, Error> {
        self.expanded_key.raw_sign_deterministic(msg, &[])
    }
}

/// The `DigestSigner` implementation for `SigningKey` uses the optional deterministic variant of ML-DSA
/// with a pre-computed μ, and only supports signing with an empty context string.
impl<P: MlDsaParams> DigestSigner<Shake256, Signature<P>> for SigningKey<P> {
    fn try_sign_digest<F: Fn(&mut Shake256) -> Result<(), Error>>(
        &self,
        f: F,
    ) -> Result<Signature<P>, Error> {
        self.expanded_key.try_sign_digest(&f)
    }
}

impl<P: MlDsaParams> PartialEq for SigningKey<P> {
    fn eq(&self, other: &Self) -> bool {
        self.ct_eq(other).into()
    }
}

impl<P: MlDsaParams> CtEq for SigningKey<P> {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.expanded_key
            .ct_eq(&other.expanded_key)
            .and(self.seed.ct_eq(&other.seed))
    }
}

impl<P: MlDsaParams> Drop for SigningKey<P> {
    fn drop(&mut self) {
        // NOTE: `expanded_key` has its own zeroizing `Drop` impl so we just need to clear `seed`
        #[cfg(feature = "zeroize")]
        self.seed.zeroize();
    }
}

#[cfg(feature = "zeroize")]
impl<P: MlDsaParams> ZeroizeOnDrop for SigningKey<P> {}

/// An ML-DSA signing key
#[derive(Clone)]
pub struct ExpandedSigningKey<P: MlDsaParams> {
    rho: B32,
    K: B32,
    pub(crate) tr: B64,
    s1: Vector<P::L>,
    s2: Vector<P::K>,
    t0: Vector<P::K>,

    // Derived values
    s1_hat: NttVector<P::L>,
    s2_hat: NttVector<P::K>,
    t0_hat: NttVector<P::K>,
    A_hat: NttMatrix<P::K, P::L>,
}

impl<P: MlDsaParams> ExpandedSigningKey<P> {
    pub(crate) fn new(
        rho: B32,
        K: B32,
        tr: B64,
        s1: Vector<P::L>,
        s2: Vector<P::K>,
        t0: Vector<P::K>,
        A_hat: NttMatrix<P::K, P::L>,
    ) -> Self {
        let s1_hat = s1.ntt();
        let s2_hat = s2.ntt();
        let t0_hat = t0.ntt();

        Self {
            rho,
            K,
            tr,
            s1,
            s2,
            t0,

            s1_hat,
            s2_hat,
            t0_hat,
            A_hat,
        }
    }

    #[inline]
    fn new_expand_a(
        rho: B32,
        K: B32,
        tr: B64,
        s1: Vector<P::L>,
        s2: Vector<P::K>,
        t0: Vector<P::K>,
    ) -> Self {
        let A_hat = expand_a(&rho);
        Self::new(rho, K, tr, s1, s2, t0, A_hat)
    }

    /// Deterministically generate an expanded signing key from the specified seed.
    ///
    /// This method reflects the ML-DSA.KeyGen_internal algorithm from FIPS 204, but only returns a
    /// signing key.
    #[must_use]
    #[inline]
    pub fn from_seed(seed: &Seed) -> Self {
        let kp = SigningKey::from_seed(seed);
        (*kp.expanded_key).clone()
    }

    /// This method reflects the ML-DSA.Sign_internal algorithm from FIPS 204. It does not
    /// include the domain separator that distinguishes between the normal and pre-hashed cases,
    /// and it does not separate the context string from the rest of the message.
    // Algorithm 7 ML-DSA.Sign_internal
    // TODO(RLB) Only expose based on a feature. Tests need access, but normal code shouldn't.
    pub fn sign_internal(&self, Mp: &[&[u8]], rnd: &B32) -> Signature<P>
    where
        P: MlDsaParams,
    {
        let mu = ScopedSecret::new(MuBuilder::internal(&self.tr, Mp));
        self.raw_sign_mu(&mu, rnd)
    }

    /// Compatibility core for deterministic/infallible upstream surfaces.
    /// Randomized signing never calls this wrapper.
    pub(crate) fn raw_sign_mu(&self, mu: &B64, rnd: &B32) -> Signature<P>
    where
        P: MlDsaParams,
    {
        self.try_raw_sign_mu(mu, rnd, None)
            .unwrap_or_else(|_| panic!("deterministic ML-DSA rejection sampling exhausted"))
    }

    /// Fallible signing core used by every randomized production surface.
    /// `attempt_limit` exists only so crate tests can exercise exhaustion.
    fn try_raw_sign_mu(
        &self,
        mu: &B64,
        rnd: &B32,
        attempt_limit: Option<usize>,
    ) -> Result<Signature<P>, Error>
    where
        P: MlDsaParams,
    {
        // Compute the private random seed
        let rhopp = ScopedSecret::new(
            H::default()
                .absorb(&self.K)
                .absorb(rnd)
                .absorb(mu)
                .squeeze_new::<hybrid_array::typenum::U64>(),
        );

        // Rejection sampling loop. Only complete L-element nonce blocks are
        // admitted, so expand_mask's two-byte `kappa + r` encoding cannot wrap.
        let kappas = rejection_kappas(P::L::USIZE)?;
        let kappas = kappas.take(attempt_limit.unwrap_or(usize::MAX));
        first_accepted(kappas, |kappa| {
            let y = ScopedSecret::new(expand_mask::<P::L, P::Gamma1>(&rhopp, kappa));
            let y_hat = ScopedSecret::new(y.ntt());
            let w_hat = ScopedSecret::new(&self.A_hat * &*y_hat);
            let w = ScopedSecret::new(w_hat.ntt_inverse());
            let w1 = ScopedSecret::new(w.high_bits::<P::TwoGamma2>());

            let w1_tilde = ScopedSecret::new(P::encode_w1(&w1));
            let c_tilde = ScopedSecret::new(
                H::default()
                    .absorb(mu)
                    .absorb(&w1_tilde)
                    .squeeze_new::<P::Lambda>(),
            );
            let c = sample_in_ball(&c_tilde, P::TAU);
            let c_hat = c.ntt();

            let cs1_hat = ScopedSecret::new(&c_hat * &self.s1_hat);
            let cs2_hat = ScopedSecret::new(&c_hat * &self.s2_hat);
            let cs1 = ScopedSecret::new(cs1_hat.ntt_inverse());
            let cs2 = ScopedSecret::new(cs2_hat.ntt_inverse());

            let z = ScopedSecret::new(&*y + &*cs1);
            let w_minus_cs2 = ScopedSecret::new(&*w - &*cs2);
            let r0 = ScopedSecret::new(w_minus_cs2.low_bits::<P::TwoGamma2>());

            if z.infinity_norm() >= P::GAMMA1_MINUS_BETA
                || r0.infinity_norm() >= P::GAMMA2_MINUS_BETA
            {
                #[cfg(test)]
                FIRST_REJECTION_COUNT.fetch_add(1, Ordering::Relaxed);
                return None;
            }

            let ct0_hat = ScopedSecret::new(&c_hat * &self.t0_hat);
            let ct0 = ScopedSecret::new(ct0_hat.ntt_inverse());
            let minus_ct0 = ScopedSecret::new(-&*ct0);
            let w_cs2_ct0 = ScopedSecret::new(&*w_minus_cs2 + &*ct0);
            let h = ScopedSecret::new(Hint::<P>::new(&minus_ct0, &w_cs2_ct0));

            if ct0.infinity_norm() >= P::Gamma2::U32 || h.hamming_weight() > P::Omega::USIZE {
                #[cfg(test)]
                SECOND_REJECTION_COUNT.fetch_add(1, Ordering::Relaxed);
                return None;
            }

            let accepted_z = ScopedSecret::new(z.mod_plus_minus::<SpecQ>());
            let z = MaybeBox::new(accepted_z.clone());
            #[cfg(test)]
            SUCCESS_COUNT.fetch_add(1, Ordering::Relaxed);
            Some(Signature {
                c_tilde: c_tilde.clone(),
                z,
                h: h.clone(),
            })
        })
    }

    /// This method reflects the randomized ML-DSA.Sign algorithm.
    ///
    /// # Errors
    ///
    /// This method will return an opaque error if the context string is more than 255 bytes long,
    /// if it fails to get enough randomness, or if rejection sampling exhausts all valid nonce
    /// blocks.
    // Algorithm 2 ML-DSA.Sign
    #[cfg(feature = "rand_core")]
    pub fn sign_randomized<R: TryCryptoRng + ?Sized>(
        &self,
        M: &[u8],
        ctx: &[u8],
        rng: &mut R,
    ) -> Result<Signature<P>, Error> {
        self.raw_sign_randomized(&[M], ctx, rng)
    }

    #[cfg(feature = "rand_core")]
    fn raw_sign_randomized<R: TryCryptoRng + ?Sized>(
        &self,
        Mp: &[&[u8]],
        ctx: &[u8],
        rng: &mut R,
    ) -> Result<Signature<P>, Error> {
        if ctx.len() > 255 {
            return Err(Error::new());
        }

        let mut rnd = ScopedSecret::new(B32::default());
        rng.try_fill_bytes(&mut rnd).map_err(|_| Error::new())?;

        let mu = ScopedSecret::new(MuBuilder::new(&self.tr, ctx).message(Mp));
        self.try_raw_sign_mu(&mu, &rnd, None)
    }

    /// This method reflects the randomized ML-DSA.Sign algorithm with a pre-computed μ.
    ///
    /// # Errors
    ///
    /// This method can return an opaque error if it fails to get enough randomness or if rejection
    /// sampling exhausts all valid nonce blocks.
    // Algorithm 2 ML-DSA.Sign (optional pre-computed μ variant)
    #[cfg(feature = "rand_core")]
    pub fn sign_mu_randomized<R: TryCryptoRng + ?Sized>(
        &self,
        mu: &B64,
        rng: &mut R,
    ) -> Result<Signature<P>, Error> {
        let mut rnd = ScopedSecret::new(B32::default());
        rng.try_fill_bytes(&mut rnd).map_err(|_| Error::new())?;

        self.try_raw_sign_mu(mu, &rnd, None)
    }

    /// This method reflects the optional deterministic variant of the ML-DSA.Sign algorithm.
    ///
    /// # Errors
    ///
    /// This method will return an opaque error if the context string is more than 255 bytes long.
    // Algorithm 2 ML-DSA.Sign (optional deterministic variant)
    pub fn sign_deterministic(&self, M: &[u8], ctx: &[u8]) -> Result<Signature<P>, Error> {
        self.raw_sign_deterministic(&[M], ctx)
    }

    /// This method reflects the optional deterministic variant of the ML-DSA.Sign algorithm with a
    /// pre-computed μ.
    // Algorithm 2 ML-DSA.Sign (optional deterministic and pre-computed μ variant)
    pub fn sign_mu_deterministic(&self, mu: &B64) -> Signature<P> {
        let rnd = B32::default();
        self.raw_sign_mu(mu, &rnd)
    }

    fn raw_sign_deterministic(&self, Mp: &[&[u8]], ctx: &[u8]) -> Result<Signature<P>, Error> {
        if ctx.len() > 255 {
            return Err(Error::new());
        }

        let mu = ScopedSecret::new(MuBuilder::new(&self.tr, ctx).message(Mp));
        Ok(self.sign_mu_deterministic(&mu))
    }

    /// This auxiliary function derives a `VerifyingKey` from a bare
    /// `ExpandedSigningKey` (even in the absence of the original seed).
    ///
    /// This is a utility function that is useful when importing the private key
    /// from an external source which does not export the seed and does not
    /// provide the precomputed public key associated with the private key
    /// itself.
    ///
    /// `ExpandedSigningKey` implements `signature::Keypair`: this inherent method is
    /// retained for convenience, so it is available for callers even when the
    /// `signature::Keypair` trait is out-of-scope.
    pub fn verifying_key(&self) -> VerifyingKey<P> {
        let kp: &dyn signature::Keypair<VerifyingKey = VerifyingKey<P>> = self;
        kp.verifying_key()
    }

    /// DEPRECATED: decode the key from an appropriately sized byte array.
    ///
    /// Note that this form is deprecated in practice; prefer to use [`ExpandedSigningKey::from_seed`].
    ///
    /// <div class="warning">
    /// <b>Panics</b>
    ///
    /// This API does not validate expanded signing keys and can potentially panic if keys are
    /// malformed or maliciously generated.
    ///
    /// To avoid panics, use [`ExpandedSigningKey::from_seed`] instead.
    /// </div>
    // Algorithm 25 skDecode
    #[deprecated(since = "0.1.0", note = "use `ExpandedSigningKey::from_seed` instead")]
    pub fn from_expanded(enc: &ExpandedSigningKeyBytes<P>) -> Self
    where
        P: MlDsaParams,
    {
        let (rho, K, tr, s1_enc, s2_enc, t0_enc) = P::split_sk(enc);
        Self::new_expand_a(
            rho.clone(),
            K.clone(),
            tr.clone(),
            P::decode_s1(s1_enc),
            P::decode_s2(s2_enc),
            P::decode_t0(t0_enc),
        )
    }

    /// DEPRECATED: encode the key in a fixed-size byte array.
    ///
    /// Note that this form is deprecated in practice; prefer to use [`SigningKey::to_seed`].
    // Algorithm 24 skEncode
    #[deprecated(since = "0.1.0", note = "use `SigningKey::to_seed` instead")]
    pub fn to_expanded(&self) -> ExpandedSigningKeyBytes<P>
    where
        P: MlDsaParams,
    {
        let s1_enc = P::encode_s1(&self.s1);
        let s2_enc = P::encode_s2(&self.s2);
        let t0_enc = P::encode_t0(&self.t0);
        P::concat_sk(
            self.rho.clone(),
            self.K.clone(),
            self.tr.clone(),
            s1_enc,
            s2_enc,
            t0_enc,
        )
    }
}

/// The `Signer` implementation for `ExpandedSigningKey` uses the optional deterministic variant of ML-DSA, and
/// only supports signing with an empty context string.  If you would like to include a context
/// string, use the [`ExpandedSigningKey::sign_deterministic`] method.
impl<P: MlDsaParams> Signer<Signature<P>> for ExpandedSigningKey<P> {
    fn try_sign(&self, msg: &[u8]) -> Result<Signature<P>, Error> {
        self.try_multipart_sign(&[msg])
    }
}

/// The `Signer` implementation for `ExpandedSigningKey` uses the optional deterministic variant of ML-DSA, and
/// only supports signing with an empty context string. If you would like to include a context
/// string, use the [`ExpandedSigningKey::sign_deterministic`] method.
impl<P: MlDsaParams> MultipartSigner<Signature<P>> for ExpandedSigningKey<P> {
    fn try_multipart_sign(&self, msg: &[&[u8]]) -> Result<Signature<P>, Error> {
        self.raw_sign_deterministic(msg, &[])
    }
}

/// The `Signer` implementation for `ExpandedSigningKey` uses the optional deterministic variant of ML-DSA
/// with a pre-computed µ, and only supports signing with an empty context string. If you would
/// like to include a context string, use the [`ExpandedSigningKey::sign_mu_deterministic`] method.
impl<P: MlDsaParams> DigestSigner<Shake256, Signature<P>> for ExpandedSigningKey<P> {
    fn try_sign_digest<F: Fn(&mut Shake256) -> Result<(), Error>>(
        &self,
        f: F,
    ) -> Result<Signature<P>, Error> {
        let mut mu = MuBuilder::new(&self.tr, &[]);
        f(mu.as_mut())?;
        let mu = ScopedSecret::new(mu.finish());

        Ok(self.sign_mu_deterministic(&mu))
    }
}

/// The [`signature::Keypair`] implementation for [`ExpandedSigningKey`] allows to derive a
/// [`VerifyingKey`] from a bare `ExpandedSigningKey` (even in the absence of the original seed).
impl<P: MlDsaParams> signature::Keypair for ExpandedSigningKey<P> {
    type VerifyingKey = VerifyingKey<P>;

    /// This is a utility function that is useful when importing the private key
    /// from an external source which does not export the seed and does not
    /// provide the precomputed public key associated with the private key
    /// itself.
    fn verifying_key(&self) -> Self::VerifyingKey {
        let As1_hat = ScopedSecret::new(&self.A_hat * &self.s1_hat);
        let As1 = ScopedSecret::new(As1_hat.ntt_inverse());
        let t = ScopedSecret::new(&*As1 + &self.s2);

        /* Discard t0 */
        let (t1, t0) = t.power2round();
        let _t0 = ScopedSecret::new(t0);

        VerifyingKey::new(self.rho.clone(), t1, self.A_hat.clone(), None)
    }
}

/// The `RandomizedSigner` implementation for `ExpandedSigningKey` only supports signing with an empty
/// context string. If you would like to include a context string, use the
/// [`ExpandedSigningKey::sign_randomized`] method.
#[cfg(feature = "rand_core")]
impl<P: MlDsaParams> RandomizedSigner<Signature<P>> for ExpandedSigningKey<P> {
    fn try_sign_with_rng<R: TryCryptoRng + ?Sized>(
        &self,
        rng: &mut R,
        msg: &[u8],
    ) -> Result<Signature<P>, Error> {
        self.try_multipart_sign_with_rng(rng, &[msg])
    }
}

/// The `RandomizedSigner` implementation for `ExpandedSigningKey` only supports signing with an empty
/// context string. If you would like to include a context string, use the
/// [`ExpandedSigningKey::sign_randomized`] method.
#[cfg(feature = "rand_core")]
impl<P: MlDsaParams> RandomizedMultipartSigner<Signature<P>> for ExpandedSigningKey<P> {
    fn try_multipart_sign_with_rng<R: TryCryptoRng + ?Sized>(
        &self,
        rng: &mut R,
        msg: &[&[u8]],
    ) -> Result<Signature<P>, Error> {
        self.raw_sign_randomized(msg, &[], rng)
    }
}

/// The `RandomizedSigner` implementation for `ExpandedSigningKey` only supports signing with an empty
/// context string. If you would like to include a context string, use the
/// [`ExpandedSigningKey::sign_mu_randomized`] method.
#[cfg(feature = "rand_core")]
impl<P: MlDsaParams> RandomizedDigestSigner<Shake256, Signature<P>> for ExpandedSigningKey<P> {
    fn try_sign_digest_with_rng<
        R: TryCryptoRng + ?Sized,
        F: Fn(&mut Shake256) -> Result<(), Error>,
    >(
        &self,
        rng: &mut R,
        f: F,
    ) -> Result<Signature<P>, Error> {
        let mut mu = MuBuilder::new(&self.tr, &[]);
        f(mu.as_mut())?;
        let mu = ScopedSecret::new(mu.finish());

        self.sign_mu_randomized(&mu, rng)
    }
}

impl<P: MlDsaParams> PartialEq for ExpandedSigningKey<P> {
    fn eq(&self, other: &Self) -> bool {
        self.ct_eq(other).into()
    }
}

impl<P: MlDsaParams> CtEq for ExpandedSigningKey<P> {
    fn ct_eq(&self, other: &Self) -> Choice {
        self.rho
            .ct_eq(&other.rho)
            .and(self.K.ct_eq(&other.K))
            .and(self.tr.ct_eq(&other.tr))
            .and(self.s1.ct_eq(&other.s1))
            .and(self.s2.ct_eq(&other.s2))
            .and(self.t0.ct_eq(&other.t0))
    }
}

impl<P: MlDsaParams> fmt::Debug for ExpandedSigningKey<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExpandedSigningKey").finish_non_exhaustive()
    }
}

impl<P: MlDsaParams> Drop for ExpandedSigningKey<P> {
    fn drop(&mut self) {
        #[cfg(feature = "zeroize")]
        {
            self.rho.zeroize();
            self.K.zeroize();
            self.tr.zeroize();
            self.s1.zeroize();
            self.s2.zeroize();
            self.t0.zeroize();
            self.s1_hat.zeroize();
            self.s2_hat.zeroize();
            self.t0_hat.zeroize();
        }
    }
}

#[cfg(feature = "zeroize")]
impl<P: MlDsaParams> ZeroizeOnDrop for ExpandedSigningKey<P> {}

#[cfg(all(test, feature = "rand_core"))]
mod downstream_tests {
    extern crate std;

    use super::*;
    use crate::{MlDsa65, SignatureEncoding};
    use signature::{
        Keypair, Verifier,
        rand_core::{TryCryptoRng, TryRng},
    };

    #[derive(Debug)]
    struct TestRngError;

    impl fmt::Display for TestRngError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("test RNG failure")
        }
    }

    impl core::error::Error for TestRngError {}

    struct FixedRng {
        byte: u8,
        consumed: usize,
    }

    impl TryRng for FixedRng {
        type Error = TestRngError;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Err(TestRngError)
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Err(TestRngError)
        }

        fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
            dst.fill(self.byte);
            self.consumed += dst.len();
            Ok(())
        }
    }

    impl TryCryptoRng for FixedRng {}

    struct PartialFailureRng {
        consumed: usize,
    }

    impl TryRng for PartialFailureRng {
        type Error = TestRngError;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Err(TestRngError)
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Err(TestRngError)
        }

        fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
            let partial = dst.len() >> 1;
            dst[..partial].fill(0xa5);
            self.consumed += partial;
            Err(TestRngError)
        }
    }

    impl TryCryptoRng for PartialFailureRng {}

    #[test]
    fn sigrelay_randomized_path_is_fallible_atomic_and_stable() {
        let seed = Seed::from([0x42; 32]);
        let key = SigningKey::<MlDsa65>::from_seed(&seed);
        let expanded = key.expanded_key();
        let message = b"sigRelay downstream ML-DSA randomized signing";
        let context = b"";

        let mut rng = FixedRng {
            byte: 0x24,
            consumed: 0,
        };
        let signature = expanded
            .sign_randomized(message, context, &mut rng)
            .expect("fixed randomized signing succeeds");
        assert_eq!(rng.consumed, 32);
        key.verifying_key()
            .verify(message, &signature)
            .expect("signature verifies");

        let rnd = B32::from([0x24; 32]);
        let mu = MuBuilder::new(&expanded.tr, context).message(&[message]);
        let direct = expanded
            .try_raw_sign_mu(&mu, &rnd, None)
            .expect("fallible fixed-input core succeeds");
        assert_eq!(signature.to_bytes(), direct.to_bytes());

        let digest: B32 = H::default().absorb(&signature.to_bytes()).squeeze_new();
        assert_eq!(
            digest.as_slice(),
            &[
                0xe0, 0x55, 0x46, 0x66, 0x07, 0xb6, 0xb9, 0x52, 0x12, 0xe4, 0x60, 0xea, 0x8e, 0xbe,
                0x44, 0x5a, 0x13, 0x78, 0x6b, 0xc6, 0xb9, 0x2f, 0xf9, 0x95, 0x9f, 0xa2, 0x73, 0xbc,
                0xc3, 0xa2, 0x20, 0xbd,
            ]
        );
    }

    #[test]
    fn sigrelay_rng_partial_failure_and_exhaustion_are_opaque_errors() {
        let seed = Seed::from([0x19; 32]);
        let key = SigningKey::<MlDsa65>::from_seed(&seed);
        let expanded = key.expanded_key();
        let mut rng = PartialFailureRng { consumed: 0 };

        let before_drops = SECRET_SCOPE_DROP_COUNT.load(Ordering::Relaxed);
        let randomized = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            expanded.sign_randomized(b"partial entropy", &[], &mut rng)
        }));
        assert!(matches!(randomized, Ok(Err(_))));
        assert_eq!(rng.consumed, 16);
        assert!(SECRET_SCOPE_DROP_COUNT.load(Ordering::Relaxed) > before_drops);

        let mu = MuBuilder::new(&expanded.tr, &[]).message(&[b"forced exhaustion"]);
        let rnd = B32::from([0x77; 32]);
        let exhausted = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            expanded.try_raw_sign_mu(&mu, &rnd, Some(0))
        }));
        assert!(matches!(exhausted, Ok(Err(_))));
    }

    #[test]
    fn sigrelay_terminal_nonce_blocks_are_complete_unique_and_fallible() {
        for block_width in [4usize, 5, 7] {
            let starts = rejection_kappas(block_width)
                .expect("supported ML-DSA block width")
                .collect::<std::vec::Vec<_>>();
            let expected_block_count = (usize::from(u16::MAX) + 1) / block_width;
            let expected_last_start = (expected_block_count - 1) * block_width;

            assert_eq!(starts.len(), expected_block_count);
            assert_eq!(
                usize::from(*starts.last().expect("nonempty schedule")),
                expected_last_start
            );

            let mut seen = std::vec![false; usize::from(u16::MAX) + 1];
            for &start in &starts {
                for offset in 0..block_width {
                    let nonce = usize::from(start) + offset;
                    assert!(nonce <= usize::from(u16::MAX));
                    assert!(!core::mem::replace(&mut seen[nonce], true));
                }
            }

            let maximum_start = usize::from(u16::MAX) - (block_width - 1);
            let next_start = expected_last_start + block_width;
            assert!(expected_last_start <= maximum_start);
            assert!(next_start > maximum_start);
            assert!(starts.iter().all(|&start| usize::from(start) != next_start));

            let mut observed = std::vec::Vec::new();
            let exhausted = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                first_accepted(
                    rejection_kappas(block_width).expect("supported ML-DSA block width"),
                    |kappa| {
                        observed.push(kappa);
                        None::<()>
                    },
                )
            }));
            assert!(matches!(exhausted, Ok(Err(_))));
            assert_eq!(observed, starts);
        }
    }

    #[test]
    fn sigrelay_key_generation_partial_rng_failure_is_raii_cleaned() {
        let mut rng = PartialFailureRng { consumed: 0 };
        let before_drops = SECRET_SCOPE_DROP_COUNT.load(Ordering::Relaxed);

        let generated = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
            SigningKey::<MlDsa65>::try_generate_from_rng(&mut rng)
        }));

        assert!(matches!(generated, Ok(Err(TestRngError))));
        assert_eq!(rng.consumed, 16);
        assert!(SECRET_SCOPE_DROP_COUNT.load(Ordering::Relaxed) > before_drops);
    }

    #[test]
    fn sigrelay_success_and_both_rejection_branches_cross_raii_cleanup() {
        FIRST_REJECTION_COUNT.store(0, Ordering::Relaxed);
        SECOND_REJECTION_COUNT.store(0, Ordering::Relaxed);
        SUCCESS_COUNT.store(0, Ordering::Relaxed);
        let drops_before = SECRET_SCOPE_DROP_COUNT.load(Ordering::Relaxed);

        let seed = Seed::from([0x5c; 32]);
        let key = SigningKey::<MlDsa65>::from_seed(&seed);
        let expanded = key.expanded_key();
        let mu = MuBuilder::new(&expanded.tr, &[]).message(&[b"branch cleanup coverage"]);

        for byte in 0..=u8::MAX {
            let rnd = B32::from([byte; 32]);
            expanded
                .try_raw_sign_mu(&mu, &rnd, None)
                .expect("fixed-input signing succeeds");
            if FIRST_REJECTION_COUNT.load(Ordering::Relaxed) > 0
                && SECOND_REJECTION_COUNT.load(Ordering::Relaxed) > 0
            {
                break;
            }
        }

        assert!(FIRST_REJECTION_COUNT.load(Ordering::Relaxed) > 0);
        assert!(SECOND_REJECTION_COUNT.load(Ordering::Relaxed) > 0);
        assert!(SUCCESS_COUNT.load(Ordering::Relaxed) > 0);
        assert!(SECRET_SCOPE_DROP_COUNT.load(Ordering::Relaxed) > drops_before);
    }
}
