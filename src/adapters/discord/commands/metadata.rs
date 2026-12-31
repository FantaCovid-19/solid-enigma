#[derive(Clone, Copy)]
pub struct CommandMetadata {
  pub id: &'static str,
  pub name_key: &'static str,
  pub description_key: &'static str,
  pub supports_prefix: bool,
  pub supports_slash: bool,
}

#[derive(Clone, Copy)]
pub enum InvocationMode {
  Prefix,
  Slash,
}
