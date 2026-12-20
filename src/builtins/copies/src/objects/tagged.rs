// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::src::objects::tagged::{
    Tagged_Number, Tagged_Object, Tagged_ReadOnly_HeapNumber, Tagged_ReadOnly_RegisteredSymbolTable,
    Tagged_RegisteredSymbolTable,
};

impl Tagged_Number {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ReadOnly_HeapNumber(other: Tagged_ReadOnly_HeapNumber) -> Self {
        Self { base: Tagged_Object::new_usize(other.base.base.base.ptr()) }
    }
}

impl Tagged_RegisteredSymbolTable {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_ReadOnly_RegisteredSymbolTable(other: Tagged_ReadOnly_RegisteredSymbolTable) -> Self {
        Self { base: other.base.base }
    }
}
