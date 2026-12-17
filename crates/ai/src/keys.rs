//! Where the assistant keeps the user's API keys between sessions: the system's key store (Windows
//! Credential Manager, macOS Keychain), never the settings file. Tests use [`MemoryKeys`].

use std::collections::HashMap;

use crate::Provider;

/// A place API keys are kept, one per provider.
pub trait KeyStore: Send {
    fn get(&self, provider: Provider) -> Option<String>;
    fn set(&mut self, provider: Provider, key: &str) -> Result<(), String>;
    fn forget(&mut self, provider: Provider) -> Result<(), String>;
}

/// Keys in memory only, gone when the app closes.
#[derive(Default)]
pub struct MemoryKeys(HashMap<&'static str, String>);

impl KeyStore for MemoryKeys {
    fn get(&self, provider: Provider) -> Option<String> {
        self.0.get(provider.id()).cloned()
    }

    fn set(&mut self, provider: Provider, key: &str) -> Result<(), String> {
        self.0.insert(provider.id(), key.to_owned());
        Ok(())
    }

    fn forget(&mut self, provider: Provider) -> Result<(), String> {
        self.0.remove(provider.id());
        Ok(())
    }
}

/// The system's key store, under the service "VietPDF AI" and the provider's id.
#[cfg(not(target_arch = "wasm32"))]
struct SystemKeys;

#[cfg(not(target_arch = "wasm32"))]
impl SystemKeys {
    const SERVICE: &str = "VietPDF AI";

    fn entry(provider: Provider) -> Result<keyring::Entry, String> {
        keyring::Entry::new(Self::SERVICE, provider.id()).map_err(|e| e.to_string())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl KeyStore for SystemKeys {
    fn get(&self, provider: Provider) -> Option<String> {
        Self::entry(provider).ok()?.get_password().ok().filter(|key| !key.trim().is_empty())
    }

    fn set(&mut self, provider: Provider, key: &str) -> Result<(), String> {
        Self::entry(provider)?.set_password(key).map_err(|e| e.to_string())
    }

    fn forget(&mut self, provider: Provider) -> Result<(), String> {
        match Self::entry(provider)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// The key store the assistant uses: in memory unless the desktop app chooses the system's.
pub struct Keys(Box<dyn KeyStore>);

impl Default for Keys {
    fn default() -> Self {
        Keys(Box::new(MemoryKeys::default()))
    }
}

impl Keys {
    /// The system's key store (Windows Credential Manager, macOS Keychain); memory on the web.
    pub fn system() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Keys(Box::new(SystemKeys))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Keys::default()
        }
    }

    pub fn get(&self, provider: Provider) -> Option<String> {
        self.0.get(provider)
    }

    pub fn set(&mut self, provider: Provider, key: &str) -> Result<(), String> {
        self.0.set(provider, key)
    }

    pub fn forget(&mut self, provider: Provider) -> Result<(), String> {
        self.0.forget(provider)
    }
}
