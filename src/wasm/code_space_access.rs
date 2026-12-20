// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/code-space-access.cc, src/wasm/code-space-access.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;

/// Within the scope, the code space is writable (and for Apple M1 also not
/// executable). After the last (nested) scope is destructed, the code space is
/// not writable.
/// This uses three different implementations, depending on the platform, flags,
/// and runtime support:
/// - On MacOS on ARM64 ("Apple M1"/Apple Silicon), it uses APRR/MAP_JIT to
/// switch only the calling thread between writable and executable. This achieves
/// "real" W^X and is thread-local and fast.
/// - When Intel PKU (aka. memory protection keys) are available, it switches
/// the protection keys' permission between writable and not writable. The
/// executable permission cannot be retracted with PKU. That is, this "only"
/// achieves write-protection, but is similarly thread-local and fast.
/// - As a fallback, we switch with {mprotect()} between R-X and RWX (due to
/// concurrent compilation and execution). This is slow and process-wide. With
/// {mprotect()}, we currently switch permissions for the entire module's memory:
///  - for AOT, that's as efficient as it can be.
///  - for Lazy, we don't have a heuristic for functions that may need patching,
///    and even if we did, the resulting set of pages may be fragmented.
///    Currently, we try and keep the number of syscalls low.
/// -  similar argument for debug time.
/// MAP_JIT on Apple M1 cannot switch permissions for smaller ranges of memory,
/// and for PKU we would need multiple keys, so both of them also switch
/// permissions for all code pages.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSpaceWriteScope {
    pub rwx_write_scope: RwxMemoryWriteScope,
}

impl CodeSpaceWriteScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RwxMemoryWriteScope::destroy(&raw mut (*this).rwx_write_scope); }
}

impl Destroy<(), (), (), 0, 0, 0> for CodeSpaceWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CodeSpaceWriteScope::destroy(this) }
}

impl rt::Destroy for CodeSpaceWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeSpaceWriteScope) { CodeSpaceWriteScope::destroy(this) }
}

impl CodeSpaceWriteScope {
    pub unsafe fn construct(this: *mut Self) {
        _ = RwxMemoryWriteScope::new(c"For wasm::CodeSpaceWriteScope.".as_ptr());
    }
}

impl Construct for CodeSpaceWriteScope {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CodeSpaceWriteScope::construct(this) }
}
