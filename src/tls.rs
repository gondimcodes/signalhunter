use rustls::crypto::CryptoProvider;

/// Constrói o `CryptoProvider` `aws-lc-rs` priorizando grupos híbridos pós-quânticos (ML-KEM / NIST FIPS 203)
/// antes das curvas elípticas clássicas.
pub fn build_pqc_crypto_provider() -> CryptoProvider {
    let mut provider = rustls::crypto::aws_lc_rs::default_provider();
    provider.kx_groups = vec![
        rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768,
        rustls::crypto::aws_lc_rs::kx_group::SECP256R1MLKEM768,
        rustls::crypto::aws_lc_rs::kx_group::X25519,
        rustls::crypto::aws_lc_rs::kx_group::SECP256R1,
        rustls::crypto::aws_lc_rs::kx_group::SECP384R1,
    ];
    provider
}

/// Instala o provedor TLS 1.3 Pós-Quântico como padrão do processo de forma idempotente
/// e retorna os nomes dos grupos de troca de chaves ativos.
pub fn install_pqc_crypto_provider() -> Vec<String> {
    let _ = build_pqc_crypto_provider().install_default();
    CryptoProvider::get_default()
        .map(|p| {
            p.kx_groups
                .iter()
                .map(|g| format!("{:?}", g.name()))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::NamedGroup;

    #[test]
    fn test_signalhunter_pqc_crypto_provider_prioritizes_mlkem768() {
        let provider = build_pqc_crypto_provider();
        assert!(
            provider.kx_groups.len() >= 5,
            "Provedor TLS deve conter grupos PQC e clássicos"
        );
        assert_eq!(
            provider.kx_groups[0].name(),
            NamedGroup::X25519MLKEM768,
            "X25519MLKEM768 deve ser o primeiro grupo de troca de chaves"
        );
        assert_eq!(
            provider.kx_groups[1].name(),
            NamedGroup::secp256r1MLKEM768,
            "SECP256R1MLKEM768 deve ser o segundo grupo de troca de chaves"
        );
        let names: Vec<NamedGroup> = provider.kx_groups.iter().map(|g| g.name()).collect();
        assert!(names.contains(&NamedGroup::X25519));
        assert!(names.contains(&NamedGroup::secp256r1));
        assert!(names.contains(&NamedGroup::secp384r1));
    }

    #[test]
    fn test_signalhunter_pqc_provider_install_default_is_idempotent() {
        let first = install_pqc_crypto_provider();
        let second = install_pqc_crypto_provider();
        assert_eq!(first, second);
        let provider =
            CryptoProvider::get_default().expect("CryptoProvider padrão deve estar instalado");
        assert_eq!(provider.kx_groups[0].name(), NamedGroup::X25519MLKEM768);
    }
}
