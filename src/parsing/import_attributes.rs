// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/import-attributes.cc, src/parsing/import-attributes.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneMap_bdc7;

impl ImportAttributesKeyComparer {
    pub unsafe fn call(this: *const Self, lhs: *const AstRawString, rhs: *const AstRawString) -> bool {
        AstRawString::Compare(lhs, rhs) < 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportAttributesKeyComparer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportAttributes {
    pub base: ZoneMap_bdc7,
}

impl ImportAttributes {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) { ZoneMap_bdc7::ctor(this as *mut ZoneMap_bdc7, zone); }
}
