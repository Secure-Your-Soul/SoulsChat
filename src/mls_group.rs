use openmls::prelude::*;
use openmls_basic_credential::SignatureKeyPair;
use openmls_rust_crypto::OpenMlsRustCrypto;

// Szkielet MLS (OpenMLS) pod czaty 1:1 i grupowe.
// TODO: pełna integracja (storage stanu, welcome/commit, transport Nym, mapowanie tożsamości).

pub struct MlsIdentity {
    pub signer: SignatureKeyPair,
    pub credential_with_key: CredentialWithKey,
}

impl MlsIdentity {
    pub fn new(identity: &[u8]) -> Self {
        let ciphersuite = Ciphersuite::MLS_128_DHKEMX25519_AES128GCM_SHA256_Ed25519;
        let credential = BasicCredential::new(identity.to_vec());
        let signature_keys = SignatureKeyPair::new(ciphersuite.signature_algorithm())
            .expect("signature keypair");
        // UWAGA: persystencja klucza podpisu do dodania przez storage provider.
        let credential_with_key = CredentialWithKey {
            credential: credential.into(),
            signature_key: signature_keys.public().into(),
        };
        Self { signer: signature_keys, credential_with_key }
    }
}

pub fn create_group(
    provider: &OpenMlsRustCrypto,
    me: &MlsIdentity,
) -> Result<MlsGroup, String> {
    MlsGroup::builder()
        .ciphersuite(Ciphersuite::MLS_128_DHKEMX25519_AES128GCM_SHA256_Ed25519)
        .build(provider, &me.signer, me.credential_with_key.clone())
        .map_err(|e| format!("{e:?}"))
}
