// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/import-attributes.cc, src/parsing/import-attributes.h

use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneMapAstRawString;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportAttributesKeyComparer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportAttributes {
    pub base: ZoneMapAstRawString,
}

rt::derives!(ImportAttributes, base: ZoneMapAstRawString);

impl ImportAttributes {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { ZoneMapAstRawString::construct(self, zone); }
}

impl ImportAttributesKeyComparer {
    pub unsafe fn call(&self, lhs: Ptr<AstRawString>, rhs: Ptr<AstRawString>) -> bool {
        AstRawString::compare(lhs, rhs) < 0
    }
}
