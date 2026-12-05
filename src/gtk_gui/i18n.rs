//! Internacionalização das strings de interface.
//!
//! A língua fonte do projeto é pt-BR. Toda string visível ao usuário deve
//! passar por [`tr`]. Hoje ela devolve o texto original; quando o suporte a
//! outros idiomas for implementado (gettext, ver TODO M10), basta trocar o
//! corpo desta função — os pontos de chamada não mudam.

/// Retorna a tradução de `msgid` no idioma ativo.
///
/// Por enquanto é um retorno direto: o msgid já está em pt-BR.
pub fn tr(msgid: &'static str) -> &'static str {
    msgid
}
