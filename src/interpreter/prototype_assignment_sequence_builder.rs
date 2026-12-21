// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/prototype-assignment-sequence-builder.cc, src/interpreter/prototype-assignment-sequence-builder.h

use crate::lib::utility::pair;
use crate::src::ast::ast::{AggregateLiteralFlags, Expression, FunctionLiteral, Literal};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::logging::unreachable;
use crate::src::codegen::compiler::Compiler;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::TaggedUnionInternalizedString;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtoAssignmentSeqBuilder {
    pub properties: ZoneVector<pair<Ptr<AstRawString>, Ptr<Expression>>>,
    pub boilerplate_description: Handle_2<ObjectBoilerplateDescription>,
}

impl ProtoAssignmentSeqBuilder {
    #[inline]
    pub unsafe fn construct(&self, properties: Ptr<ZoneVector<pair<Ptr<AstRawString>, Ptr<Expression>>>>) {
        self.properties.construct_move(properties);
        self.m().boilerplate_description = Handle_2::<ObjectBoilerplateDescription>::new();
    }

    /// Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn get_or_build_boilerplate_description<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        script: Handle_2<Script>,
    ) -> Handle_2<ObjectBoilerplateDescription>
    where
        Self: BuildBoilerplateDescription<IsolateT>,
    {
        if self.boilerplate_description.base.is_null() {
            <Self as BuildBoilerplateDescription<IsolateT>>::build_boilerplate_description(self, isolate, script);
        }
        self.boilerplate_description
    }

    pub unsafe fn get_boilerplate_value<IsolateT: Copy>(
        expression: Ptr<Expression>,
        isolate: Ptr<IsolateT>,
        script: Handle_2<Script>,
    ) -> DirectHandle<Object, Handle<Object>>
    where
        Literal: BuildValue<IsolateT>,
        Compiler: GetSharedFunctionInfo<IsolateT>,
    {
        if expression.is_literal() {
            return <Literal as BuildValue<IsolateT>>::build_value(&expression.as_literal_mut(), isolate);
        }
        if expression.is_function_literal() {
            let shared_info = <Compiler as GetSharedFunctionInfo<IsolateT>>::get_shared_function_info(
                expression.as_function_literal_mut(),
                <DirectHandle<Script>>::from_handle(script),
                isolate,
            );
            // DCHECK(!shared_info.is_null());
            return DirectHandle::from_direct_handle_shared_function_info(shared_info);
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn properties(&self) -> Ptr<ZoneVector<pair<Ptr<AstRawString>, Ptr<Expression>>>> { self.properties.p() }
}

pub trait BuildBoilerplateDescription<IsolateT>: Sized {
    unsafe fn build_boilerplate_description(&self, isolate: Ptr<IsolateT>, script: Handle_2<Script>);
}

impl ProtoAssignmentSeqBuilder {
    /// Populate the boilerplate description.
    pub unsafe fn build_boilerplate_description_isolate(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) {
        if !self.boilerplate_description.base.is_null() {
            return;
        }
        let prop_sz = self.properties.size() as u32;
        let boilerplate_description = isolate.factory().new_object_boilerplate_description::<Isolate>(prop_sz, prop_sz);
        let mut position: i32 = 0;
        let mut i: usize = 0;
        while i < self.properties.size() {
            let pair = *self.properties.at_mut(i);
            let key_str = pair.first;
            let key = <DirectHandle<InternalizedString>>::from_handle(key_str.string());
            let value = Self::get_boilerplate_value(pair.second, isolate, script);
            boilerplate_description.set_key_value(
                position,
                TaggedUnionInternalizedString::from_tagged(key.deref()),
                value.deref_object(),
            );
            position = position.wrapping_add(1);
            i += 1;
        }
        boilerplate_description.set_flags(AggregateLiteralFlags::NoFlags as i32);
        self.m().boilerplate_description = boilerplate_description;
    }

    pub unsafe fn build_boilerplate_description_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        script: Handle_2<Script>,
    ) {
        if !self.boilerplate_description.base.is_null() {
            return;
        }
        let prop_sz = self.properties.size() as u32;
        let boilerplate_description =
            isolate.factory().new_object_boilerplate_description::<LocalIsolate>(prop_sz, prop_sz);
        let mut position: i32 = 0;
        let mut i: usize = 0;
        while i < self.properties.size() {
            let pair = *self.properties.at_mut(i);
            let key_str = pair.first;
            let key = <DirectHandle<InternalizedString>>::from_handle(key_str.string());
            let value = Self::get_boilerplate_value(pair.second, isolate, script);
            boilerplate_description.set_key_value(
                position,
                TaggedUnionInternalizedString::from_tagged(key.deref()),
                value.deref_object(),
            );
            position = position.wrapping_add(1);
            i += 1;
        }
        boilerplate_description.set_flags(AggregateLiteralFlags::NoFlags as i32);
        self.m().boilerplate_description = boilerplate_description;
    }
}

rt::forward!(ProtoAssignmentSeqBuilder as BuildBoilerplateDescription<Isolate>: build_boilerplate_description(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) = Self::build_boilerplate_description_isolate);
rt::forward!(ProtoAssignmentSeqBuilder as BuildBoilerplateDescription<LocalIsolate>: build_boilerplate_description(&self, isolate: Ptr<LocalIsolate>, script: Handle_2<Script>) = Self::build_boilerplate_description_local_isolate);

pub trait BuildValue<IsolateT>: Sized {
    unsafe fn build_value(&self, isolate: Ptr<IsolateT>) -> DirectHandle<Object, Handle<Object>>;
}

pub trait GetSharedFunctionInfo<IsolateT>: Sized {
    unsafe fn get_shared_function_info(
        literal: Ptr<FunctionLiteral>,
        script: DirectHandle<Script>,
        isolate: Ptr<IsolateT>,
    ) -> DirectHandle<SharedFunctionInfo>;
}
