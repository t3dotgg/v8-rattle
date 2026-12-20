// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/code-entrypoint-tag.h

use crate::src::common::globals::kBitsPerSystemPointer;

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

pub const kCodeEntrypointTagShift: i32 = 57;

pub const kCodeEntrypointTagMask: usize = 0x7f << kCodeEntrypointTagShift;

pub type CodeEntrypointTag = usize;
pub const kJSEntrypointTag: CodeEntrypointTag = 0;
pub const kWasmEntrypointTag: CodeEntrypointTag = 1 << kCodeEntrypointTagShift;
pub const kBytecodeHandlerEntrypointTag: CodeEntrypointTag = 2 << kCodeEntrypointTagShift;
pub const kLoadWithVectorICHandlerEntrypointTag: CodeEntrypointTag = 3 << kCodeEntrypointTagShift;
pub const kStoreWithVectorICHandlerEntrypointTag: CodeEntrypointTag = 4 << kCodeEntrypointTagShift;
pub const kStoreTransitionICHandlerEntrypointTag: CodeEntrypointTag = 5 << kCodeEntrypointTagShift;
pub const kRegExpEntrypointTag: CodeEntrypointTag = 6 << kCodeEntrypointTagShift;
/// TODO(ishell): this is only necessary for wasm which generates indirect
/// calls to WasmCEntry builtin via Code object. We should call it via
/// builtin pointer instead and remove this tag.
pub const kCEntryEntrypointTag: CodeEntrypointTag = 7 << kCodeEntrypointTagShift;
// TODO(saelo): create more of these tags.

/// Tag to use for Code objects with stub linkage created by unittests.
pub const kCodeEntrypointTagForTesting: CodeEntrypointTag = 0x7c << kCodeEntrypointTagShift;
/// Tag to use for Code objects corresponding to currently disabled builtins.
pub const kDisabledBuiltinEntrypointTag: CodeEntrypointTag = 0x7d << kCodeEntrypointTagShift;
/// Sentinel tag to use for code that should never be called.
pub const kInvalidEntrypointTag: CodeEntrypointTag = 0x7f << kCodeEntrypointTagShift;

// All tags must fit into the 7 tag bits of an x64 entry on LA57.
const _: () = assert!(kCodeEntrypointTagShift + 7 <= kBitsPerSystemPointer);
