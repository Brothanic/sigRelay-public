//! V2-STORE-001/002/003: versioned authenticated A/B/C bundle, with atomic CAS.
//! Backends receive ciphertext only. No plaintext/key cache survives an operation.
use super::{AtomicBlob, Random, MAX_BLOB};
use crate::{
    keys::{KeyError, PlatformKeys},
    reader::Reader,
    Error, P,
};
use chacha20poly1305::{
    aead::{AeadInOut, KeyInit},
    Tag, XChaCha20Poly1305, XNonce,
};
use std::sync::Mutex;
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"SRV2ENC\0";
pub(super) trait Payload: Sized {
    const VERSION: u16;
    fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Error>;
    fn decode(bytes: &[u8]) -> Result<Self, Error>;
}
pub(super) struct Envelope<B, K, R, F> {
    backend: B,
    keys: Mutex<K>,
    pub(super) random: R,
    namespace: [u8; 32],
    pub(super) incarnation: [u8; 32],
    format: std::marker::PhantomData<F>,
}
impl<B: AtomicBlob, K: PlatformKeys, R: Random, F: Payload> Envelope<B, K, R, F> {
    /// Explicitly create a fresh platform key and absent data. Existing aliases
    /// MUST be rejected by PlatformKeys::create, never reused or overwritten.
    /// A failed create may leave an unused key; lifecycle recovery is explicit.
    pub fn create(
        backend: B,
        mut keys: K,
        mut random: R,
        namespace: [u8; 32],
        bundle: F,
    ) -> Result<Self, Error> {
        bundle.encode()?; // Validate before creating a key.
        let mut incarnation = [0; 32];
        random.fill(&mut incarnation)?;
        let mut root = Zeroizing::new([0u8; 32]);
        random.fill(root.as_mut())?;
        keys.create(&namespace).map_err(key_error)?;
        let mut store = Self {
            backend,
            keys: Mutex::new(keys),
            random,
            namespace,
            incarnation,
            format: std::marker::PhantomData,
        };
        let context = store.context();
        let wrapped = store
            .keys
            .lock()
            .map_err(|_| Error::Unavailable)?
            .seal(&namespace, &context, root.as_ref())
            .map_err(key_error)?;
        let bytes = store.encrypt(&bundle, &wrapped, root.as_ref())?;
        store.backend.replace(None, &bytes)?;
        Ok(store)
    }
    /// No creation, repair, reset or platform fallback on any failure.
    pub fn open(backend: B, keys: K, random: R, namespace: [u8; 32]) -> Result<Self, Error> {
        let bytes = backend.barrier(false)?;
        let header = parse(&bytes, &namespace, F::VERSION)?;
        let store = Self {
            backend,
            keys: Mutex::new(keys),
            random,
            namespace,
            incarnation: header.incarnation,
            format: std::marker::PhantomData,
        };
        store.decrypt(&bytes)?;
        store.backend.finish_settle(&bytes)?;
        Ok(store)
    }
    pub fn load(&self) -> Result<F, Error> {
        Ok(self.decrypt(&self.backend.read()?)?.0)
    }
    pub fn barrier(&self, ambiguous: bool) -> Result<(), Error> {
        let bytes = self.backend.barrier(ambiguous)?;
        self.decrypt(&bytes)?;
        self.backend.finish_settle(&bytes)
    }
    pub fn update<T>(
        &mut self,
        change: impl FnOnce(F) -> Result<(F, T), Error>,
    ) -> Result<T, Error> {
        let before = self.backend.read()?;
        let (old, root) = self.decrypt(&before)?;
        let (next, result) = change(old)?;
        let header = parse(&before, &self.namespace, F::VERSION)?;
        let bytes = self.encrypt(&next, header.wrapped, &root)?;
        self.backend.replace(Some(&before), &bytes)?;
        Ok(result)
    }
    fn context(&self) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend(MAGIC);
        v.extend(F::VERSION.to_be_bytes());
        v.extend(P::TUPLE);
        v.extend(P::ENVIRONMENT_ID);
        v.extend(self.namespace);
        v.extend(self.incarnation);
        v
    }
    fn root(&self, wrapped: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error> {
        let root = self
            .keys
            .lock()
            .map_err(|_| Error::Unavailable)?
            .open(&self.namespace, &self.context(), wrapped)
            .map_err(key_error)?;
        if root.len() != 32 {
            return Err(Error::Rejected);
        }
        Ok(root)
    }
    pub(super) fn encrypt(
        &mut self,
        bundle: &F,
        wrapped: &[u8],
        root: &[u8],
    ) -> Result<Vec<u8>, Error> {
        if wrapped.is_empty() || wrapped.len() > 4096 {
            return Err(Error::Rejected);
        }
        let mut plain = bundle.encode()?;
        let mut nonce = [0; 24];
        self.random.fill(&mut nonce)?;
        let mut out = self.context();
        out.extend(
            u32::try_from(wrapped.len())
                .map_err(|_| Error::Rejected)?
                .to_be_bytes(),
        );
        out.extend(wrapped);
        out.extend(nonce);
        let size = plain.len().checked_add(16).ok_or(Error::Rejected)?;
        out.extend(
            u32::try_from(size)
                .map_err(|_| Error::Rejected)?
                .to_be_bytes(),
        );
        let cipher = XChaCha20Poly1305::new_from_slice(root).map_err(|_| Error::Rejected)?;
        // Encrypt in-place so failed or transient plaintext is always zeroized.
        use chacha20poly1305::aead::Buffer;
        let tag = cipher
            .encrypt_inout_detached(&XNonce::from(nonce), &out, plain.as_mut_slice().into())
            .map_err(|_| Error::Rejected)?;
        Buffer::extend_from_slice(&mut *plain, &tag).map_err(|_| Error::Rejected)?;
        out.extend(plain.iter());
        if out.len() > MAX_BLOB {
            return Err(Error::Rejected);
        }
        Ok(out)
    }
    fn decrypt(&self, bytes: &[u8]) -> Result<(F, Zeroizing<Vec<u8>>), Error> {
        let h = parse(bytes, &self.namespace, F::VERSION)?;
        if h.incarnation != self.incarnation {
            return Err(Error::Stale);
        }
        let root = self.root(h.wrapped)?;
        let cipher = XChaCha20Poly1305::new_from_slice(&root).map_err(|_| Error::Rejected)?;
        let mut plain = Zeroizing::new(h.ciphertext.to_vec());
        let split = plain.len().checked_sub(16).ok_or(Error::Rejected)?;
        let (body, tag) = plain.split_at_mut(split);
        cipher
            .decrypt_inout_detached(
                <&XNonce>::try_from(h.nonce).map_err(|_| Error::Rejected)?,
                h.aad,
                body.into(),
                <&Tag>::try_from(&*tag).map_err(|_| Error::Rejected)?,
            )
            .map_err(|_| Error::Rejected)?;
        plain.truncate(split);
        Ok((F::decode(&plain)?, root))
    }
}
fn key_error(error: KeyError) -> Error {
    match error {
        KeyError::Missing => Error::KeyMissing,
        KeyError::Rejected => Error::KeyRecovery,
        KeyError::Unavailable => Error::Unavailable,
    }
}
pub(super) struct Header<'a> {
    incarnation: [u8; 32],
    wrapped: &'a [u8],
    nonce: &'a [u8],
    pub(super) aad: &'a [u8],
    ciphertext: &'a [u8],
}
pub(super) fn parse<'a>(
    bytes: &'a [u8],
    namespace: &[u8; 32],
    version: u16,
) -> Result<Header<'a>, Error> {
    if bytes.len() > MAX_BLOB {
        return Err(Error::Rejected);
    }
    let mut r = Reader::new(bytes);
    if r.take(8)? != MAGIC
        || r.take(2)? != version.to_be_bytes()
        || r.take(8)? != P::TUPLE
        || r.take(32)? != P::ENVIRONMENT_ID
        || r.take(32)? != namespace
    {
        return Err(Error::Rejected);
    }
    let incarnation = r.take(32)?.try_into().map_err(|_| Error::Rejected)?;
    let n = r.count(4096, 0)?;
    if n == 0 {
        return Err(Error::Rejected);
    }
    let wrapped = r.take(n)?;
    let nonce = r.take(24)?;
    let n = r.count(MAX_BLOB, 0)?;
    let offset = bytes
        .len()
        .checked_sub(r.remaining().len())
        .ok_or(Error::Rejected)?;
    let aad = bytes.get(..offset).ok_or(Error::Rejected)?;
    let ciphertext = r.take(n)?;
    if !r.remaining().is_empty() || n < 16 {
        return Err(Error::Rejected);
    }
    Ok(Header {
        incarnation,
        wrapped,
        nonce,
        aad,
        ciphertext,
    })
}
