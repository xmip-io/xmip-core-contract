//! One issue as it crosses the C ABI: its words kept, and the diagnostic
//! that lends them.

use xcore::Severity;
use xmip_core_abi::ffi::{Diagnostic, Str, severity, status};

use crate::ValidationIssue;

pub(crate) struct Finding {
    message: String,
    location: String,
    severity: i32,
}

impl From<ValidationIssue> for Finding {
    fn from(issue: ValidationIssue) -> Self {
        Self {
            message: format!("{}: {}", issue.code, issue.message),
            location: issue.path.unwrap_or_default(),
            severity: match issue.severity {
                Severity::Error => severity::ERROR,
                Severity::Warning => severity::WARNING,
                Severity::Information => severity::INFORMATION,
            },
        }
    }
}

impl Finding {
    /// The diagnostic `xmip_module.h` section 3 has, lent by this.
    pub(crate) fn diagnostic(&self) -> Diagnostic<'_> {
        Diagnostic {
            code: status::CONTRACT,
            severity: self.severity,
            message: Str::new(&self.message),
            location: Str::new(&self.location),
            offset: u64::MAX,
        }
    }
}
