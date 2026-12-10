//! Release-excluded PROTO fixture workaround. Generation 2 is bound by an actual
//! A.12 certificate. The predecessor tuple is accepted by this fixture only.
//! This is not the generation-1 provisioning path; no gen-1 login claim is made.
use crate::Error;
use sigrelay_crypto::{
    login::{client::LoginSigner, rotation, AuthPin, SharePin},
    XWingSecret,
};
use sigrelay_store::boundary;
use sigrelay_wire::SelectedWireProfile as P;
/// Client-only generated private material; never copied into a relay fixture.
pub struct DeviceFixture {
    pub share_private: XWingSecret,
    pub signer: LoginSigner,
    pub public: PublicDeviceFixture,
}
/// I2-shaped public test record. It is never an enrollment or account-authority API.
pub struct PublicDeviceFixture {
    pub account_id: [u8; 32],
    pub device_ref: [u8; 32],
    pub enabled: bool,
    pub messaging_participation: bool,
    pub relationship_control: bool,
    pub share: SharePin,
    pub auth: AuthPin,
    pub predecessor: AuthPin,
    pub rotation_certificate: Vec<u8>,
}
pub fn device(clock: u64) -> Result<DeviceFixture, Error> {
    let mut material = sigrelay_store::development::DevelopmentAuthority(Zeroizing::new([0; 384]));
    getrandom::fill(material.0.as_mut()).map_err(|_| Error::Unavailable)?;
    restore(clock, &material)
}
use zeroize::Zeroizing;
/// Only client-generated protected authority; not an enrollment/import API.
pub fn restore(
    clock: u64,
    material: &sigrelay_store::development::DevelopmentAuthority,
) -> Result<DeviceFixture, Error> {
    let field = |start, end| material.0.get(start..end).ok_or(Error::Rejected);
    let device = field(224, 256)?.try_into().map_err(|_| Error::Rejected)?;
    let previous_signer = LoginSigner::from_seed(Zeroizing::new(
        field(96, 160)?.try_into().map_err(|_| Error::Rejected)?,
    ))
    .map_err(|_| Error::Rejected)?;
    let previous = AuthPin::proto_fixture_generation_one(
        device,
        field(320, 352)?.try_into().map_err(|_| Error::Rejected)?,
        previous_signer.public_key(),
        boundary(),
    )
    .map_err(|_| Error::Rejected)?;
    let share_private = XWingSecret::from_seed(Zeroizing::new(
        field(0, 32)?.try_into().map_err(|_| Error::Rejected)?,
    ));
    let signer = LoginSigner::from_seed(Zeroizing::new(
        field(32, 96)?.try_into().map_err(|_| Error::Rejected)?,
    ))
    .map_err(|_| Error::Rejected)?;
    let share_id: [u8; 32] = field(256, 288)?.try_into().map_err(|_| Error::Rejected)?;
    let auth_id: [u8; 32] = field(288, 320)?.try_into().map_err(|_| Error::Rejected)?;
    let mut core = P::TUPLE.to_vec();
    core.extend(device);
    core.extend(1u64.to_be_bytes());
    core.extend(2u64.to_be_bytes());
    core.extend(2u64.to_be_bytes());
    core.extend(share_id);
    core.extend(share_private.public_key().map_err(|_| Error::Rejected)?);
    core.extend(auth_id);
    core.extend(signer.public_key());
    core.extend(clock.to_be_bytes());
    core.extend(1u16.to_be_bytes());
    let certificate =
        rotation::signing::certificate(&core, &previous_signer, &signer, &previous, boundary())
            .map_err(|_| Error::Rejected)?;
    let (share, auth) =
        rotation::verify(&certificate, &previous, 1, boundary()).map_err(|_| Error::Rejected)?;
    let public = PublicDeviceFixture {
        account_id: field(352, 384)?.try_into().map_err(|_| Error::Rejected)?,
        device_ref: device,
        enabled: true,
        messaging_participation: true,
        relationship_control: true,
        share,
        auth,
        predecessor: previous,
        rotation_certificate: certificate.to_vec(),
    };
    Ok(DeviceFixture {
        share_private,
        signer,
        public,
    })
}
