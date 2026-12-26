//! What a provider writes to ship a contract as a module: who it is, and
//! the one line that exports it.

/// Who ships the module and its version, as the descriptor carries them.
#[derive(Clone, Copy, Debug)]
pub struct Identity {
    /// The provider's name, the second segment of its repositories' names.
    pub provider: &'static str,
    /// The standard the contract implements: `csv`, `edi-x12`, a provider's
    /// own.
    pub standard: &'static str,
    /// The module's own version.
    pub version: (u32, u32, u32),
}

/// Export a Rust contract as a loadable module: the one symbol a node
/// resolves, `xmip_create_module_v1`, over the factory given, named by its
/// provider, the standard it implements and its own version.
#[macro_export]
macro_rules! export_contract {
    ($factory:expr, provider = $provider:literal, standard = $standard:literal,
     version = ($major:literal, $minor:literal, $patch:literal)) => {
        /// The module's entry point, header section 2.
        ///
        /// # Safety
        /// Called by a host across the C boundary; see
        /// `contract::export::create`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn xmip_create_module_v1(
            host: *const ::core::ffi::c_void,
            out: *mut ::core::ffi::c_void,
        ) -> i32 {
            // Nothing unwinds into the host (specification section 6).
            $crate::export::guarded($crate::export::status::PANIC, || {
                // Evaluated here, outside the unsafe block, so a caller's
                // expression is never run with unsafe permitted.
                let factory = $factory;
                let identity = $crate::export::Identity {
                    provider: $provider,
                    standard: $standard,
                    version: ($major, $minor, $patch),
                };
                // SAFETY: the host's pointers are passed through unchanged.
                unsafe { $crate::export::create(host, out, factory, identity) }
            })
        }
    };
}
