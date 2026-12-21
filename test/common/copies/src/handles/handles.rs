// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use crate::src::handles::handles::DirectHandle;
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::wasm::wasm_module::WireBytesRef;
use rt::{Place as _, Ptr, Text as _};

/// ----------------------------------------------------------------------------
/// When conservative stack scanning is disabled, DirectHandle is a wrapper
/// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
/// semantics, DirectHandle be implicitly created from an IndirectHandle, but
/// does not implicitly convert to an IndirectHandle.
rt::leads!(DirectHandle<TrustedPodArray<WireBytesRef>> => TrustedPodArray<WireBytesRef>, |this| this.arrow().arrow().arrow());
