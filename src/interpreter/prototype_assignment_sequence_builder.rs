// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/prototype-assignment-sequence-builder.cc, src/interpreter/prototype-assignment-sequence-builder.h

use crate::src::ast::ast::{AggregateLiteralFlags, AstNode, Expression, Literal};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::logging::unreachable;
use crate::src::codegen::compiler::{Compiler, GetSharedFunctionInfo};
use crate::src::execution::isolate::{BigintProcessor, Factory};
use crate::src::handles::handles::{DirectHandle, DirectHandle_2, Handle, Handle_2};
use crate::src::heap::factory::AllocationTypeForInPlaceInternalizableString;
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, EmptyString, FactoryBase, Isolate, NewNumber, NewRawStringWithMap, NullValue,
    ReadOnlyRoots, TheHoleValue, ToBoolean, UndefinedValue,
};
use crate::src::numbers::conversions::{Construct, StringToBigIntHelper};
use crate::src::objects::bigint::{FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::literal_objects::{Make, ObjectBoilerplateDescription};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::UnionInternalizedString;
use crate::src::zone::zone_containers::ZoneVectorAstRawString;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtoAssignmentSeqBuilder {
    pub properties: ZoneVectorAstRawString,
    pub boilerplate_description: Handle<ObjectBoilerplateDescription>,
}

impl ProtoAssignmentSeqBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, properties: *mut ZoneVectorAstRawString) {
        ZoneVectorAstRawString::construct_move(&raw mut (*this).properties, properties);
        (*this).boilerplate_description = Handle::<ObjectBoilerplateDescription>::new();
    }

    /// Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn get_or_build_boilerplate_description<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        script: Handle<Script>,
    ) -> Handle<ObjectBoilerplateDescription>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        ObjectBoilerplateDescription: Make<IsolateT>,
        FactoryBase<T>: Isolate<IsolateT>
            + NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap,
        IsolateT: Factory<T> + BigintProcessor,
        TaggedSmi: DirectHandle_2<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
        Compiler: GetSharedFunctionInfo<IsolateT>,
    {
        if (*this).boilerplate_description.base.is_null() {
            Self::build_boilerplate_description::<IsolateT, T>(this, isolate, script);
        }
        (*this).boilerplate_description
    }

    /// Populate the boilerplate description.
    pub unsafe fn build_boilerplate_description<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        script: Handle<Script>,
    ) where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        ObjectBoilerplateDescription: Make<IsolateT>,
        FactoryBase<T>: Isolate<IsolateT>
            + NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap,
        IsolateT: Factory<T> + BigintProcessor,
        TaggedSmi: DirectHandle_2<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
        Compiler: GetSharedFunctionInfo<IsolateT>,
    {
        if !(*this).boilerplate_description.base.is_null() {
            return;
        }
        let prop_sz = ZoneVectorAstRawString::size(&raw const (*this).properties) as u32;
        let boilerplate_description = FactoryBase::<T>::new_object_boilerplate_description::<IsolateT>(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            prop_sz,
            prop_sz,
        );
        let mut position: i32 = 0;
        let mut i: usize = 0;
        while i < ZoneVectorAstRawString::size(&raw const (*this).properties) {
            let pair = *ZoneVectorAstRawString::at(&raw mut (*this).properties, i);
            let key_str = pair.first;
            let key = DirectHandle::<InternalizedString>::from_handle(AstRawString::string(key_str));
            let value = Self::get_boilerplate_value::<IsolateT, T>(pair.second, isolate, script);
            ObjectBoilerplateDescription::set_key_value(
                boilerplate_description.arrow().arrow(),
                position,
                TaggedUnion::<UnionInternalizedString, TaggedObject>::from_tagged::<InternalizedString>(key.deref()),
                value.deref_object(),
            );
            position = position.wrapping_add(1);
            i += 1;
        }
        ObjectBoilerplateDescription::set_flags(
            boilerplate_description.arrow().arrow(),
            AggregateLiteralFlags::NoFlags as i32,
        );
        (*this).boilerplate_description = boilerplate_description;
    }

    pub unsafe fn get_boilerplate_value<IsolateT: Copy, T: Copy>(
        expression: *mut Expression,
        isolate: *mut IsolateT,
        script: Handle<Script>,
    ) -> DirectHandle<Object>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        TaggedSmi: DirectHandle_2<IsolateT, Smi>,
        FactoryBase<T>: NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>,
        IsolateT: Factory<T> + BigintProcessor,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
        Compiler: GetSharedFunctionInfo<IsolateT>,
    {
        if (*expression).base.is_literal() {
            return Literal::build_value::<IsolateT, T>(AstNode::as_literal(expression as *mut AstNode), isolate);
        }
        if (*expression).base.is_function_literal() {
            let shared_info = <Compiler as GetSharedFunctionInfo<IsolateT>>::get_shared_function_info(
                AstNode::as_function_literal(expression as *mut AstNode),
                DirectHandle::<Script>::from_handle(script),
                isolate,
            );
            return DirectHandle::from_direct_handle_shared_function_info(shared_info);
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn properties(this: *mut Self) -> *const ZoneVectorAstRawString { &raw const (*this).properties }
}
