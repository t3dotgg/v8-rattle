// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/code-entrypoint-tag.h

use crate::src::common::globals::BITS_PER_SYSTEM_POINTER;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// A tag to distinguish code pointers with different calling conventions.
//
// When the sandbox is enabled, we assume that an attacker cannot modify memory
// outside of the sandbox and so the code pointer table achieves a form of
// coarse-grained control-flow integrity (CFI) for code running in the sandbox:
// indirect control flow transfers initiated by such code (for example,
// invoking a JavaScript or WebAssembly function or a compiled RegExp) will
// always land at a valid code entrypoint. However, this is not enough:
// different types of code may use different calling conventions or
// incompatible signatures. Further, some internal builtins may not expect to
// be called indirectly in this way at all. CodeEntrypointTags are therefore
// used to achieve fine-grained CFI: used appropriately, they guarantee that
// the callee and caller of such control-flow transfers are compatible. As
// such, two code objects should use the same tag iff they can safely be
// interchanged at all (indirect) callsites.
//
// Implementation-wise, the tags are simply XORed into the top bits of the
// entrypoint pointer in the CPT and hardcoded at the callsite, where the
// pointer is untagged (again via XOR) prior to invoking it. If the tags do not
// match, the resulting pointer will be invalid and cause a safe crash.
// TODO(saelo): on Arm64, we could probably use PAC instead of XORing the tag
// into the pointer. This may be more efficient.

pub const CODE_ENTRYPOINT_TAG_SHIFT: i32 = 57;

pub const CODE_ENTRYPOINT_TAG_MASK: usize = 0x7f << CODE_ENTRYPOINT_TAG_SHIFT;

pub type CodeEntrypointTag = usize;
pub const JS_ENTRYPOINT_TAG: CodeEntrypointTag = 0;
pub const WASM_ENTRYPOINT_TAG: CodeEntrypointTag = 1 << CODE_ENTRYPOINT_TAG_SHIFT;
pub const BYTECODE_HANDLER_ENTRYPOINT_TAG: CodeEntrypointTag = 2 << CODE_ENTRYPOINT_TAG_SHIFT;
pub const LOAD_WITH_VECTOR_IC_HANDLER_ENTRYPOINT_TAG: CodeEntrypointTag = 3 << CODE_ENTRYPOINT_TAG_SHIFT;
pub const STORE_WITH_VECTOR_IC_HANDLER_ENTRYPOINT_TAG: CodeEntrypointTag = 4 << CODE_ENTRYPOINT_TAG_SHIFT;
pub const STORE_TRANSITION_IC_HANDLER_ENTRYPOINT_TAG: CodeEntrypointTag = 5 << CODE_ENTRYPOINT_TAG_SHIFT;
pub const REGEXP_ENTRYPOINT_TAG: CodeEntrypointTag = 6 << CODE_ENTRYPOINT_TAG_SHIFT;
/// TODO(ishell): this is only necessary for wasm which generates indirect
/// calls to WasmCEntry builtin via Code object. We should call it via
/// builtin pointer instead and remove this tag.
pub const C_ENTRY_ENTRYPOINT_TAG: CodeEntrypointTag = 7 << CODE_ENTRYPOINT_TAG_SHIFT;
// TODO(saelo): create more of these tags.

/// Tag to use for Code objects with stub linkage created by unittests.
pub const CODE_ENTRYPOINT_TAG_FOR_TESTING: CodeEntrypointTag = 0x7c << CODE_ENTRYPOINT_TAG_SHIFT;
/// Tag to use for Code objects corresponding to currently disabled builtins.
pub const DISABLED_BUILTIN_ENTRYPOINT_TAG: CodeEntrypointTag = 0x7d << CODE_ENTRYPOINT_TAG_SHIFT;
/// Sentinel tag to use for code that should never be called.
pub const INVALID_ENTRYPOINT_TAG: CodeEntrypointTag = 0x7f << CODE_ENTRYPOINT_TAG_SHIFT;

// All tags must fit into the 7 tag bits of an x64 entry on LA57.
const _: () = assert!(CODE_ENTRYPOINT_TAG_SHIFT + 7 <= BITS_PER_SYSTEM_POINTER);
