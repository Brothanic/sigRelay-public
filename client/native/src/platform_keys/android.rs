//! Direct safe JNI binding to Android Keystore (API >=23; build frozen at 28).
//! The Android bootstrap supplies JavaVM without exposing key bytes to Dart.
//! App bootstrap/reset must serialize key lifecycle across all app processes.
use super::{KeyError, PlatformKeys};
use jni::{
    jni_sig, jni_str,
    objects::{JByteArray, JObject, JValue},
    Env, JavaVM,
};
use std::sync::Mutex;
use zeroize::Zeroizing;

static LIFECYCLE: Mutex<()> = Mutex::new(());
#[derive(Clone)]
pub struct AndroidKeystore {
    vm: JavaVM,
}
struct Failure(KeyError);
impl From<jni::errors::Error> for Failure {
    fn from(_: jni::errors::Error) -> Self {
        Self(KeyError::Unavailable)
    }
}
type Result<T> = std::result::Result<T, Failure>;
impl AndroidKeystore {
    pub fn new(vm: JavaVM) -> Self {
        Self { vm }
    }
    fn run<T>(
        &self,
        f: impl FnOnce(&mut Env<'_>) -> Result<T>,
    ) -> std::result::Result<T, KeyError> {
        let _guard = LIFECYCLE.lock().map_err(|_| KeyError::Unavailable)?;
        self.vm
            .attach_current_thread_for_scope(|env| {
                // Scoped attachment stashes then rethrows unrelated pending exceptions
                // (PreReThrowPostCatch). Our errors never describe exceptions.
                let result = env.with_local_frame(64, f);
                if env.exception_check() {
                    env.exception_clear();
                    return Err(Failure(KeyError::Unavailable));
                }
                result
            })
            .map_err(|e: Failure| e.0)
    }
}
fn alias(namespace: &[u8; 32]) -> String {
    use std::fmt::Write;
    let mut out = String::from("sigrelay.store.v1.");
    for b in namespace {
        let _ = write!(out, "{b:02x}");
    }
    out
}
fn keystore<'a>(e: &mut Env<'a>) -> Result<JObject<'a>> {
    let provider = e.new_string("AndroidKeyStore")?;
    let store = e
        .call_static_method(
            jni_str!("java/security/KeyStore"),
            jni_str!("getInstance"),
            jni_sig!("(Ljava/lang/String;)Ljava/security/KeyStore;"),
            &[JValue::Object(&provider)],
        )?
        .l()?;
    e.call_method(
        &store,
        jni_str!("load"),
        jni_sig!("(Ljava/security/KeyStore$LoadStoreParameter;)V"),
        &[JValue::Object(&JObject::null())],
    )?;
    Ok(store)
}
fn contains(e: &mut Env<'_>, store: &JObject<'_>, name: &JObject<'_>) -> Result<bool> {
    Ok(e.call_method(
        store,
        jni_str!("containsAlias"),
        jni_sig!("(Ljava/lang/String;)Z"),
        &[JValue::Object(name)],
    )?
    .z()?)
}
fn key<'a>(e: &mut Env<'a>, store: &JObject<'a>, name: &JObject<'a>) -> Result<JObject<'a>> {
    if !contains(e, store, name)? {
        return Err(Failure(KeyError::Missing));
    }
    let key = e
        .call_method(
            store,
            jni_str!("getKey"),
            jni_sig!("(Ljava/lang/String;[C)Ljava/security/Key;"),
            &[JValue::Object(name), JValue::Object(&JObject::null())],
        )
        .map_err(|_| provider_failure(e))?
        .l()?;
    if key.is_null() {
        return Err(Failure(KeyError::Missing));
    }
    Ok(key)
}
// Only known permanent failures warrant recovery guidance. Clear the exception
// before querying its type and never read its message or provider details.
fn provider_failure(e: &mut Env<'_>) -> Failure {
    if let Some(exception) = e.exception_occurred() {
        e.exception_clear();
        for class in [
            jni_str!("javax/crypto/AEADBadTagException"),
            jni_str!("android/security/keystore/KeyPermanentlyInvalidatedException"),
        ] {
            match e.is_instance_of(&exception, class) {
                Ok(true) => return Failure(KeyError::Rejected),
                Ok(false) => (),
                Err(_) => {
                    e.exception_clear();
                    break;
                }
            }
        }
    }
    Failure(KeyError::Unavailable)
}
/// Clear temporary Java byte arrays even when doFinal throws. No Java exceptions
/// are retained/logged. JVM/provider internal copies cannot be explicitly wiped.
fn final_bytes(e: &mut Env<'_>, cipher: &JObject<'_>, input: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    let java = e.byte_array_from_slice(input)?;
    let result = e
        .call_method(
            cipher,
            jni_str!("doFinal"),
            jni_sig!("([B)[B"),
            &[JValue::Object(&java)],
        )
        .map_err(|_| provider_failure(e));
    java.set_region(e, 0, &vec![0i8; input.len()])?;
    let output = JByteArray::cast_local(e, result?.l()?)?;
    let bytes = e.convert_byte_array(&output).map(Zeroizing::new);
    let n = output.len(e)?;
    output.set_region(e, 0, &vec![0i8; n])?;
    Ok(bytes?)
}
fn cipher<'a>(e: &mut Env<'a>) -> Result<JObject<'a>> {
    let transform = e.new_string("AES/GCM/NoPadding")?;
    Ok(e.call_static_method(
        jni_str!("javax/crypto/Cipher"),
        jni_str!("getInstance"),
        jni_sig!("(Ljava/lang/String;)Ljavax/crypto/Cipher;"),
        &[JValue::Object(&transform)],
    )?
    .l()?)
}
fn aad(e: &mut Env<'_>, cipher: &JObject<'_>, context: &[u8]) -> Result<()> {
    let java = e.byte_array_from_slice(context)?;
    e.call_method(
        cipher,
        jni_str!("updateAAD"),
        jni_sig!("([B)V"),
        &[JValue::Object(&java)],
    )?;
    Ok(())
}
impl PlatformKeys for AndroidKeystore {
    fn has_alias(&mut self, namespace: &[u8; 32]) -> std::result::Result<bool, KeyError> {
        self.run(|e| {
            let store = keystore(e)?;
            let name = e.new_string(alias(namespace))?;
            contains(e, &store, &name)
        })
    }

    fn create(&mut self, namespace: &[u8; 32]) -> std::result::Result<(), KeyError> {
        self.run(|e| {
            let store = keystore(e)?;
            let name = e.new_string(alias(namespace))?;
            if contains(e, &store, &name)? {
                return Err(Failure(KeyError::Rejected));
            }
            let builder = e.new_object(
                jni_str!("android/security/keystore/KeyGenParameterSpec$Builder"),
                jni_sig!("(Ljava/lang/String;I)V"),
                &[JValue::Object(&name), JValue::Int(3)],
            )?;
            for (method, value) in [
                (jni_str!("setBlockModes"), "GCM"),
                (jni_str!("setEncryptionPaddings"), "NoPadding"),
            ] {
                let string = e.new_string(value)?;
                let values = e.new_object_array(1, jni_str!("java/lang/String"), &string)?;
                e.call_method(
                    &builder,
                    method,
                    jni_sig!("([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;"),
                    &[JValue::Object(&values)],
                )?;
            }
            e.call_method(
                &builder,
                jni_str!("setKeySize"),
                jni_sig!("(I)Landroid/security/keystore/KeyGenParameterSpec$Builder;"),
                &[JValue::Int(256)],
            )?;
            e.call_method(
                &builder,
                jni_str!("setRandomizedEncryptionRequired"),
                jni_sig!("(Z)Landroid/security/keystore/KeyGenParameterSpec$Builder;"),
                &[JValue::Bool(true)],
            )?;
            e.call_method(
                &builder,
                jni_str!("setUserAuthenticationRequired"),
                jni_sig!("(Z)Landroid/security/keystore/KeyGenParameterSpec$Builder;"),
                &[JValue::Bool(false)],
            )?;
            let spec = e
                .call_method(
                    &builder,
                    jni_str!("build"),
                    jni_sig!("()Landroid/security/keystore/KeyGenParameterSpec;"),
                    &[],
                )?
                .l()?;
            let algorithm = e.new_string("AES")?;
            let provider = e.new_string("AndroidKeyStore")?;
            let generator = e
                .call_static_method(
                    jni_str!("javax/crypto/KeyGenerator"),
                    jni_str!("getInstance"),
                    jni_sig!("(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/KeyGenerator;"),
                    &[JValue::Object(&algorithm), JValue::Object(&provider)],
                )?
                .l()?;
            e.call_method(
                &generator,
                jni_str!("init"),
                jni_sig!("(Ljava/security/spec/AlgorithmParameterSpec;)V"),
                &[JValue::Object(&spec)],
            )?;
            e.call_method(&generator, jni_str!("generateKey"), jni_sig!("()Ljavax/crypto/SecretKey;"), &[])?;
            Ok(())
        })
    }
    fn seal(
        &mut self,
        namespace: &[u8; 32],
        context: &[u8],
        plaintext: &[u8],
    ) -> std::result::Result<Vec<u8>, KeyError> {
        if plaintext.len() != 32 || context.len() > 1024 {
            return Err(KeyError::Rejected);
        }
        self.run(|e| {
            let store = keystore(e)?;
            let name = e.new_string(alias(namespace))?;
            let key = key(e, &store, &name)?;
            let cipher = cipher(e)?;
            e.call_method(
                &cipher,
                jni_str!("init"),
                jni_sig!("(ILjava/security/Key;)V"),
                &[JValue::Int(1), JValue::Object(&key)],
            )?;
            aad(e, &cipher, context)?;
            let encrypted = final_bytes(e, &cipher, plaintext)?;
            let iv_object = e
                .call_method(&cipher, jni_str!("getIV"), jni_sig!("()[B"), &[])?
                .l()?;
            let iv = JByteArray::cast_local(e, iv_object)?;
            let nonce = e.convert_byte_array(&iv)?;
            if nonce.len() != 12 || encrypted.len() != 48 {
                return Err(Failure(KeyError::Rejected));
            }
            let mut out = vec![1];
            out.extend(nonce);
            out.extend(encrypted.iter());
            Ok(out)
        })
    }
    fn open(
        &mut self,
        namespace: &[u8; 32],
        context: &[u8],
        wrapped: &[u8],
    ) -> std::result::Result<Zeroizing<Vec<u8>>, KeyError> {
        if wrapped.len() != 61 || wrapped.first() != Some(&1) || context.len() > 1024 {
            return Err(KeyError::Rejected);
        }
        self.run(|e| {
            let store = keystore(e)?;
            let name = e.new_string(alias(namespace))?;
            let key = key(e, &store, &name)?;
            let cipher = cipher(e)?;
            let nonce =
                e.byte_array_from_slice(wrapped.get(1..13).ok_or(Failure(KeyError::Rejected))?)?;
            let parameters = e.new_object(
                jni_str!("javax/crypto/spec/GCMParameterSpec"),
                jni_sig!("(I[B)V"),
                &[JValue::Int(128), JValue::Object(&nonce)],
            )?;
            e.call_method(
                &cipher,
                jni_str!("init"),
                jni_sig!("(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V"),
                &[
                    JValue::Int(2),
                    JValue::Object(&key),
                    JValue::Object(&parameters),
                ],
            )
            .map_err(|_| provider_failure(e))?;
            aad(e, &cipher, context)?;
            let bytes = final_bytes(
                e,
                &cipher,
                wrapped.get(13..).ok_or(Failure(KeyError::Rejected))?,
            )?;
            if bytes.len() != 32 {
                return Err(Failure(KeyError::Rejected));
            }
            Ok(bytes)
        })
    }
    fn destroy(&mut self, namespace: &[u8; 32]) -> std::result::Result<(), KeyError> {
        self.run(|e| {
            let store = keystore(e)?;
            let name = e.new_string(alias(namespace))?;
            e.call_method(
                &store,
                jni_str!("deleteEntry"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::Object(&name)],
            )?;
            Ok(())
        })
    }
}
