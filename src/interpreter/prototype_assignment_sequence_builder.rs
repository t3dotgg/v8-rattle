// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/prototype-assignment-sequence-builder.cc, src/interpreter/prototype-assignment-sequence-builder.h

use crate::src::ast::ast::{AggregateLiteral, AstNode, Expression, Literal};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::compiler::Compiler;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_InternalizedString, DirectHandle_Object, DirectHandle_Script, Handle_ObjectBoilerplateDescription,
    Handle_Script,
};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::tagged::Tagged_a697;
use crate::src::zone::zone_containers::ZoneVector_379b;

impl ProtoAssignmentSeqBuilder {
    // Populate the boilerplate description.
    pub unsafe fn BuildBoilerplateDescription_Isolate(this: *mut Self, isolate: *mut Isolate, script: Handle_Script) {
        if !(*this).boilerplate_description_.base.is_null() {
            return;
        }
        let prop_sz = ZoneVector_379b::size(&raw const (*this).properties_) as u32;
        let boilerplate_description = FactoryBase_Factory::NewObjectBoilerplateDescription(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            prop_sz,
            prop_sz,
        );
        let mut position: i32 = 0;
        let mut i: usize = 0;
        while i < ZoneVector_379b::size(&raw const (*this).properties_) {
            let pair = *ZoneVector_379b::at(&raw mut (*this).properties_, i);
            let key_str = pair.first;
            let key = DirectHandle_InternalizedString::new_InternalizedString(AstRawString::string(key_str));
            let value = Self::GetBoilerplateValue_Isolate(pair.second, isolate, script);
            ObjectBoilerplateDescription::set_key_value(
                boilerplate_description.op_arrow().op_arrow(),
                position,
                Tagged_a697::new_InternalizedString(key.op_deref()),
                value.op_deref(),
            );
            position = position.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        ObjectBoilerplateDescription::set_flags(
            boilerplate_description.op_arrow().op_arrow(),
            AggregateLiteral::kNoFlags as i32,
        );
        (*this).boilerplate_description_ = boilerplate_description;
    }

    pub unsafe fn BuildBoilerplateDescription_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        script: Handle_Script,
    ) {
        if !(*this).boilerplate_description_.base.is_null() {
            return;
        }
        let prop_sz = ZoneVector_379b::size(&raw const (*this).properties_) as u32;
        let boilerplate_description = FactoryBase_LocalFactory::NewObjectBoilerplateDescription(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            prop_sz,
            prop_sz,
        );
        let mut position: i32 = 0;
        let mut i: usize = 0;
        while i < ZoneVector_379b::size(&raw const (*this).properties_) {
            let pair = *ZoneVector_379b::at(&raw mut (*this).properties_, i);
            let key_str = pair.first;
            let key = DirectHandle_InternalizedString::new_InternalizedString(AstRawString::string(key_str));
            let value = Self::GetBoilerplateValue_LocalIsolate(pair.second, isolate, script);
            ObjectBoilerplateDescription::set_key_value(
                boilerplate_description.op_arrow().op_arrow(),
                position,
                Tagged_a697::new_InternalizedString(key.op_deref()),
                value.op_deref(),
            );
            position = position.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        ObjectBoilerplateDescription::set_flags(
            boilerplate_description.op_arrow().op_arrow(),
            AggregateLiteral::kNoFlags as i32,
        );
        (*this).boilerplate_description_ = boilerplate_description;
    }

    // static
    pub unsafe fn GetBoilerplateValue_Isolate(
        expression: *mut Expression,
        isolate: *mut Isolate,
        script: Handle_Script,
    ) -> DirectHandle_Object {
        if (*expression).base.IsLiteral() {
            return Literal::BuildValue_Isolate(AstNode::AsLiteral(expression as *mut AstNode), isolate);
        }
        if (*expression).base.IsFunctionLiteral() {
            let shared_info = Compiler::GetSharedFunctionInfo_Isolate(
                AstNode::AsFunctionLiteral(expression as *mut AstNode),
                DirectHandle_Script::new_Script(script),
                isolate,
            );
            return DirectHandle_Object::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(shared_info);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetBoilerplateValue_LocalIsolate(
        expression: *mut Expression,
        isolate: *mut LocalIsolate,
        script: Handle_Script,
    ) -> DirectHandle_Object {
        if (*expression).base.IsLiteral() {
            return Literal::BuildValue_LocalIsolate(AstNode::AsLiteral(expression as *mut AstNode), isolate);
        }
        if (*expression).base.IsFunctionLiteral() {
            let shared_info = Compiler::GetSharedFunctionInfo_LocalIsolate(
                AstNode::AsFunctionLiteral(expression as *mut AstNode),
                DirectHandle_Script::new_Script(script),
                isolate,
            );
            return DirectHandle_Object::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(shared_info);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtoAssignmentSeqBuilder {
    pub properties_: ZoneVector_379b,
    pub boilerplate_description_: Handle_ObjectBoilerplateDescription,
}

impl ProtoAssignmentSeqBuilder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, properties: *mut ZoneVector_379b) {
        ZoneVector_379b::ctor(&raw mut (*this).properties_, properties);
        (*this).boilerplate_description_ = Handle_ObjectBoilerplateDescription::new();
    }

    // Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn GetOrBuildBoilerplateDescription_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        script: Handle_Script,
    ) -> Handle_ObjectBoilerplateDescription {
        if (*this).boilerplate_description_.base.is_null() {
            Self::BuildBoilerplateDescription_Isolate(this, isolate, script);
        }
        (*this).boilerplate_description_
    }

    #[inline]
    pub unsafe fn GetOrBuildBoilerplateDescription_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        script: Handle_Script,
    ) -> Handle_ObjectBoilerplateDescription {
        if (*this).boilerplate_description_.base.is_null() {
            Self::BuildBoilerplateDescription_LocalIsolate(this, isolate, script);
        }
        (*this).boilerplate_description_
    }

    #[inline]
    pub unsafe fn properties(this: *mut Self) -> *const ZoneVector_379b { &raw const (*this).properties_ }
}
