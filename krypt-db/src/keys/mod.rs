pub mod sealing;
pub mod signing;
pub mod tpm;
pub mod yubikey;

pub use sealing::{
    SealError, SealedBlob, SoftwareKeySealer, SovereignSealVault, SovereignSealedBlob,
};
pub use signing::{
    verify_ml_dsa_standalone, verify_signature, SigningKeyError, SoftwareSigningKey,
    SovereignIdentity, SovereignIdentityError,
};
pub use tpm::{SoftwareTpmBridge, TpmError, TpmSealedBlob};
pub use yubikey::{SoftwareYubiKeyBridge, YubiKeyError};
