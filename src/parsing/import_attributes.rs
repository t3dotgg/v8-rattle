// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/import-attributes.cc, src/parsing/import-attributes.h

use crate::lib::utility::CallWithLhsAndLhsAstModuleRequest;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::zone::zone::{ConstructWithZone, Zone};
use crate::src::zone::zone_containers::ZoneMapAstRawString;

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

impl ImportAttributes {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneMapAstRawString::construct(this as *mut ZoneMapAstRawString, zone);
    }
}

rt::forward!(ImportAttributes as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

impl ImportAttributesKeyComparer {
    pub unsafe fn call(this: *const Self, lhs: *const AstRawString, rhs: *const AstRawString) -> bool {
        AstRawString::compare(lhs, rhs) < 0
    }
}

rt::forward!(ImportAttributesKeyComparer as CallWithLhsAndLhsAstModuleRequest<AstRawString>: call(this: *const Self, lhs: *const AstRawString, rhs: *const AstRawString) -> bool = Self::call);
