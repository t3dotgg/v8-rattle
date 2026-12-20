// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-revec-phase.cc, src/compiler/turboshaft/wasm-revec-phase.h
// What libv8.so has in another form than src/compiler/turboshaft/wasm_revec_phase.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRevecVerifier {
    pub handler: function<__policy_func<unsafe fn(*const __policy_storage, *const Graph)>>,
}
