#[cfg(all(feature = "proto-app", not(feature = "proto-network-app")))]
use crate::lifecycle::proto::Provisioner;
#[cfg(feature = "proto-network-app")]
use crate::network_app::Provisioner;
// JNI Context hand-off only. Dart exclusively uses the checked C ABI.
#[cfg(feature = "proto-app")]
use jni::{jni_sig, jni_str, objects::JString};
use sigrelay_bridge::AbiStatus as E;
/// JVM invokes with attached EnvUnowned and valid local references.
#[no_mangle]
pub extern "system" fn Java_dev_sigrelay_sigrelay_1memory_MainActivity_nativeInit<'a>(
    mut unowned: jni::EnvUnowned<'a>,
    _this: jni::objects::JObject<'a>,
    context: jni::objects::JObject<'a>,
) -> i32 {
    #[cfg(not(feature = "proto-app"))]
    {
        let _ = (&mut unowned, context);
        E::Unsupported as i32
    }
    #[cfg(feature = "proto-app")]
    {
        let outcome = unowned.with_env(|env| -> Result<i32, jni::errors::Error> {
            let result = (|| -> Result<i32, jni::errors::Error> {
                if env
                    .call_method(
                        &context,
                        jni_str!("isDeviceProtectedStorage"),
                        jni_sig!("()Z"),
                        &[],
                    )?
                    .z()?
                {
                    return Ok(E::Rejected as i32);
                }
                let dir = env
                    .call_method(
                        &context,
                        jni_str!("getNoBackupFilesDir"),
                        jni_sig!("()Ljava/io/File;"),
                        &[],
                    )?
                    .l()?;
                let path = env
                    .call_method(
                        &dir,
                        jni_str!("getAbsolutePath"),
                        jni_sig!("()Ljava/lang/String;"),
                        &[],
                    )?
                    .l()?;
                let path = JString::cast_local(env, path)?.try_to_string(env)?;
                let vm = env.get_java_vm()?;
                Ok(
                    match sigrelay_bridge::bootstrap::install(crate::android_app::Provisioner {
                        no_backup: path.into(),
                        keys: crate::platform_keys::android::AndroidKeystore::new(vm),
                    }) {
                        Ok(()) => E::Ok as i32,
                        Err(e) => e as i32,
                    },
                )
            })();
            if env.exception_check() {
                env.exception_clear();
            }
            Ok(result.unwrap_or(E::Unavailable as i32))
        });
        match outcome.into_outcome() {
            jni::Outcome::Ok(code) => code,
            _ => E::Unavailable as i32,
        }
    }
}
