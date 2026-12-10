//! Client-only PROTO network authority inventory. No transport/session secrets.
//! The store owns this fixed versioned codec; native owns generation and key use.
use crate::{reader::Reader, Error, P};
use zeroize::Zeroizing;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum Side {
    P0 = 0,
    P1 = 1,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum Phase {
    Local = 0,
    Ready = 1,
}
#[derive(Clone)]
pub struct Descriptor {
    pub context: [u8; 32],
    pub direction: u16,
    pub item: [u8; 48],
    pub key_id: [u8; 32],
    pub slot: u16,
}
/// No Debug/Display/equality. Seeds erase on drop; public fields are not authority
/// to enroll a peer. Synthetic A is selected by side/direction, never imported.
#[derive(Clone)]
pub struct NetworkAuthority {
    pub share_seed: Zeroizing<[u8; 32]>,
    pub auth_seed: Zeroizing<[u8; 64]>,
    pub predecessor_seed: Zeroizing<[u8; 64]>,
    pub receive_seed: Zeroizing<[u8; 32]>,
    pub device: [u8; 32],
    pub share_id: [u8; 32],
    pub auth_id: [u8; 32],
    pub predecessor_id: [u8; 32],
    pub account: [u8; 32],
    pub side: Side,
    pub phase: Phase,
    pub session: [u8; 32],
    /// Digest of the compiled public config, including its trust and endpoint.
    pub config: [u8; 32],
    /// Public clock for the stable rotation-certificate core. Signing is randomized;
    /// this field is not an exact certificate-byte cache.
    pub certificate_at: u64,
    pub outgoing: Descriptor,
    pub incoming: Descriptor,
    pub route: [u8; 32],
    pub queue: [u8; 32],
    /// Absent while local-only. No half-initialized ready record is accepted.
    pub peer_receive_public: Option<[u8; 1216]>,
}
impl NetworkAuthority {
    pub fn validate(&self) -> Result<(), Error> {
        let out = match self.side {
            Side::P0 => 0x8300,
            Side::P1 => 0x8301,
        };
        if self.outgoing.direction != out
            || self.incoming.direction != (out ^ 1)
            || self.outgoing.context == self.incoming.context
            || self.outgoing.item == self.incoming.item
            || self.outgoing.key_id == self.incoming.key_id
            || self.certificate_at == 0
            || matches!(
                (self.phase, self.peer_receive_public.is_some()),
                (Phase::Local, true) | (Phase::Ready, false)
            )
        {
            return Err(Error::Rejected);
        }
        for id in [
            &self.device,
            &self.share_id,
            &self.auth_id,
            &self.predecessor_id,
            &self.account,
            &self.session,
            &self.config,
            &self.route,
            &self.queue,
            &self.outgoing.context,
            &self.incoming.context,
            &self.outgoing.key_id,
            &self.incoming.key_id,
        ] {
            if id.iter().all(|v| *v == 0) {
                return Err(Error::Rejected);
            }
        }
        for d in [&self.outgoing, &self.incoming] {
            if d.item.iter().all(|v| *v == 0) || d.slot != 0 {
                return Err(Error::Rejected);
            }
        }
        if let Some(public) = &self.peer_receive_public {
            sigrelay_crypto::bundle5_provider::check_xwing_public_key(public)
                .map_err(|_| Error::Rejected)?;
        }
        Ok(())
    }
    pub fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Error> {
        self.validate()?;
        // Fixed lengths are checked by decode too. Allocate before any seed copy.
        let mut out = Zeroizing::new(Vec::with_capacity(if self.peer_receive_public.is_some() {
            1990
        } else {
            774
        }));
        out.extend(b"SRNETKEY\0\x01");
        out.extend(P::TUPLE);
        out.extend(P::ENVIRONMENT_ID);
        out.extend((self.side as u16).to_be_bytes());
        out.extend((self.phase as u16).to_be_bytes());
        out.extend(self.session);
        out.extend(self.config);
        out.extend(self.certificate_at.to_be_bytes());
        out.extend(self.share_seed.iter());
        out.extend(self.auth_seed.iter());
        out.extend(self.predecessor_seed.iter());
        out.extend(self.receive_seed.iter());
        for id in [
            self.device,
            self.share_id,
            self.auth_id,
            self.predecessor_id,
            self.account,
        ] {
            out.extend(id);
        }
        for d in [&self.outgoing, &self.incoming] {
            out.extend(d.context);
            out.extend(d.direction.to_be_bytes());
            out.extend(d.item);
            out.extend(d.key_id);
            out.extend(d.slot.to_be_bytes());
        }
        out.extend(self.route);
        out.extend(self.queue);
        if let Some(public) = self.peer_receive_public {
            out.extend(public);
        }
        Ok(out)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        // Exact fixed lengths before any allocation; phase selects the optional tail.
        if bytes.len() != 774 && bytes.len() != 1990 {
            return Err(Error::Rejected);
        }
        let mut r = Reader::new(bytes);
        if r.take(10)? != b"SRNETKEY\0\x01"
            || r.take(8)? != P::TUPLE
            || r.take(32)? != P::ENVIRONMENT_ID
        {
            return Err(Error::Rejected);
        }
        let side = match r.u16()? {
            0 => Side::P0,
            1 => Side::P1,
            _ => return Err(Error::Rejected),
        };
        let phase = match r.u16()? {
            0 => Phase::Local,
            1 => Phase::Ready,
            _ => return Err(Error::Rejected),
        };
        let a = Self {
            side,
            phase,
            session: r.array()?,
            config: r.array()?,
            certificate_at: r.u64()?,
            share_seed: Zeroizing::new(r.array()?),
            auth_seed: Zeroizing::new(r.array()?),
            predecessor_seed: Zeroizing::new(r.array()?),
            receive_seed: Zeroizing::new(r.array()?),
            device: r.array()?,
            share_id: r.array()?,
            auth_id: r.array()?,
            predecessor_id: r.array()?,
            account: r.array()?,
            outgoing: descriptor(&mut r)?,
            incoming: descriptor(&mut r)?,
            route: r.array()?,
            queue: r.array()?,
            peer_receive_public: match phase {
                Phase::Local => None,
                Phase::Ready => Some(r.array()?),
            },
        };
        if !r.remaining().is_empty() {
            return Err(Error::Rejected);
        }
        a.validate()?;
        Ok(a)
    }
}
fn descriptor(r: &mut Reader<'_>) -> Result<Descriptor, Error> {
    Ok(Descriptor {
        context: r.array()?,
        direction: r.u16()?,
        item: r.array()?,
        key_id: r.array()?,
        slot: r.u16()?,
    })
}
