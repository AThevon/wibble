//! Where the brain keeps an API key: the macOS Keychain, as a generic
//! password whose service is Wibble's bundle id, never `settings.json`.
//! Behind a trait, so the tests keep theirs in memory and never touch the
//! login keychain.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Mutex};

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSData, NSDictionary, NSNumber, NSString};

/// A store of small secrets by account name.
pub trait Secrets {
    /// The secret kept for `account`, if any.
    fn get(&self, account: &str) -> Result<Option<String>, String>;
    /// Keeps `secret` for `account`, over any kept before.
    fn set(&self, account: &str, secret: &str) -> Result<(), String>;
    /// Forgets the secret of `account` (nothing kept is fine).
    fn delete(&self, account: &str) -> Result<(), String>;
}

/// Secrets in memory, shared between clones: for tests.
#[derive(Clone, Default)]
pub struct InMemory(Arc<Mutex<HashMap<String, String>>>);

impl Secrets for InMemory {
    fn get(&self, account: &str) -> Result<Option<String>, String> {
        Ok(self
            .0
            .lock()
            .map_err(|e| e.to_string())?
            .get(account)
            .cloned())
    }

    fn set(&self, account: &str, secret: &str) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|e| e.to_string())?
            .insert(account.to_string(), secret.to_string());
        Ok(())
    }

    fn delete(&self, account: &str) -> Result<(), String> {
        self.0.lock().map_err(|e| e.to_string())?.remove(account);
        Ok(())
    }
}

/// The login keychain, generic passwords of `service`.
pub struct Keychain {
    pub service: String,
}

type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type OSStatus = i32;

const ERR_SEC_SUCCESS: OSStatus = 0;
const ERR_SEC_ITEM_NOT_FOUND: OSStatus = -25300;
const ERR_SEC_DUPLICATE_ITEM: OSStatus = -25299;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecClass: CFStringRef;
    static kSecClassGenericPassword: CFStringRef;
    static kSecAttrService: CFStringRef;
    static kSecAttrAccount: CFStringRef;
    static kSecValueData: CFStringRef;
    static kSecReturnData: CFStringRef;
    fn SecItemAdd(attributes: CFTypeRef, result: *mut CFTypeRef) -> OSStatus;
    fn SecItemCopyMatching(query: CFTypeRef, result: *mut CFTypeRef) -> OSStatus;
    fn SecItemUpdate(query: CFTypeRef, changes: CFTypeRef) -> OSStatus;
    fn SecItemDelete(query: CFTypeRef) -> OSStatus;
}

/// A Security constant, bridged to the `NSString` it is.
fn key(constant: CFStringRef) -> &'static NSString {
    // SAFETY: Security's `kSec...` constants are immutable CFStrings that
    // live as long as the process; CFString is toll-free bridged to NSString.
    unsafe { &*(constant as *const NSString) }
}

fn dictionary(pairs: &[(CFStringRef, &AnyObject)]) -> Retained<NSDictionary<NSString, AnyObject>> {
    let keys: Vec<&NSString> = pairs.iter().map(|(k, _)| key(*k)).collect();
    let values: Vec<&AnyObject> = pairs.iter().map(|(_, v)| *v).collect();
    NSDictionary::from_slices(&keys, &values)
}

fn failed(what: &str, status: OSStatus) -> String {
    format!("{what}: Keychain error {status}")
}

impl Keychain {
    /// The keychain items of Wibble's bundle id.
    pub fn wibble() -> Keychain {
        Keychain {
            service: crate::paths::BUNDLE_ID.to_string(),
        }
    }

    /// The query naming `account`'s generic password.
    fn query(
        &self,
        account: &str,
        extra: &[(CFStringRef, &AnyObject)],
    ) -> Retained<NSDictionary<NSString, AnyObject>> {
        let service = NSString::from_str(&self.service);
        let account = NSString::from_str(account);
        // SAFETY: the constants are read once each, as immutable statics.
        let (class, generic, attr_service, attr_account) = unsafe {
            (
                kSecClass,
                kSecClassGenericPassword,
                kSecAttrService,
                kSecAttrAccount,
            )
        };
        let mut pairs: Vec<(CFStringRef, &AnyObject)> = vec![
            (class, key(generic) as &AnyObject),
            (attr_service, &service as &AnyObject),
            (attr_account, &account as &AnyObject),
        ];
        pairs.extend_from_slice(extra);
        dictionary(&pairs)
    }
}

impl Secrets for Keychain {
    fn get(&self, account: &str) -> Result<Option<String>, String> {
        let yes = NSNumber::new_bool(true);
        // SAFETY: an immutable static.
        let return_data = unsafe { kSecReturnData };
        let query = self.query(account, &[(return_data, &yes as &AnyObject)]);
        let mut found: CFTypeRef = std::ptr::null();
        // SAFETY: a valid query dictionary; `found` receives a +1 CFData or nothing.
        let status = unsafe { SecItemCopyMatching(&*query as *const _ as CFTypeRef, &mut found) };
        match status {
            ERR_SEC_SUCCESS if !found.is_null() => {
                // SAFETY: Security returns a retained CFData, bridged to NSData; we own it now.
                let data: Retained<NSData> =
                    unsafe { Retained::from_raw(found as *mut NSData) }.ok_or("no data")?;
                Ok(String::from_utf8(data.to_vec()).ok())
            }
            ERR_SEC_SUCCESS | ERR_SEC_ITEM_NOT_FOUND => Ok(None),
            other => Err(failed("reading the key", other)),
        }
    }

    fn set(&self, account: &str, secret: &str) -> Result<(), String> {
        let data = NSData::with_bytes(secret.as_bytes());
        // SAFETY: an immutable static.
        let value = unsafe { kSecValueData };
        let item = self.query(account, &[(value, &data as &AnyObject)]);
        // SAFETY: a valid attributes dictionary; no result is asked for.
        let status = unsafe { SecItemAdd(&*item as *const _ as CFTypeRef, std::ptr::null_mut()) };
        match status {
            ERR_SEC_SUCCESS => Ok(()),
            ERR_SEC_DUPLICATE_ITEM => {
                let query = self.query(account, &[]);
                let changes = dictionary(&[(value, &data as &AnyObject)]);
                // SAFETY: two valid dictionaries.
                let status = unsafe {
                    SecItemUpdate(
                        &*query as *const _ as CFTypeRef,
                        &*changes as *const _ as CFTypeRef,
                    )
                };
                if status == ERR_SEC_SUCCESS {
                    Ok(())
                } else {
                    Err(failed("saving the key", status))
                }
            }
            other => Err(failed("saving the key", other)),
        }
    }

    fn delete(&self, account: &str) -> Result<(), String> {
        let query = self.query(account, &[]);
        // SAFETY: a valid query dictionary.
        let status = unsafe { SecItemDelete(&*query as *const _ as CFTypeRef) };
        match status {
            ERR_SEC_SUCCESS | ERR_SEC_ITEM_NOT_FOUND => Ok(()),
            other => Err(failed("forgetting the key", other)),
        }
    }
}
