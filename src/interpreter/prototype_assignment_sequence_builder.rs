// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/prototype-assignment-sequence-builder.cc, src/interpreter/prototype-assignment-sequence-builder.h

use crate::lib::utility::pair;
use crate::src::ast::modules;
use crate::src::ast::ast::{
    AggregateLiteralFlags, AstNode, DirectHandle, Expression, Literal, NewNumber, NullValue, TheHoleValue, ToBoolean,
    UndefinedValue,
};
use crate::src::ast::ast_value_factory::{AstRawString, EmptyString, Factory};
use crate::src::base::logging::unreachable;
use crate::src::codegen::compiler;
use crate::src::codegen::compiler::{Compiler, CreateAndSetUncompiledData, Serialize};
use crate::src::handles::handles;
use crate::src::handles::handles::{Handle, New};
use crate::src::heap::factory_base;
use crate::src::heap::factory_base::{
    AllocateRaw, AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, FactoryBase,
    GetAndIncNextUniqueSfiId, IndirectHandle, InitAndPublish, Isolate, MakeWithIsolateAndBoilerplate,
    NewRawStringWithMap, ReadOnlyRoots,
};
use crate::src::numbers::conversions::{BigintProcessor, Construct, StringToBigIntHelper};
use crate::src::objects::bigint::{FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, UncompiledData, UncompiledDataWithPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedSmi, TaggedUnionInternalizedString};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::parsing::preparse_data::ProducedPreparseData;
use crate::src::sandbox::isolate::ForSandbox;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtoAssignmentSeqBuilder {
    pub properties: ZoneVector<pair<*const AstRawString, *mut Expression>>,
    pub boilerplate_description: Handle<ObjectBoilerplateDescription>,
}

impl ProtoAssignmentSeqBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, properties: *mut ZoneVector<pair<*const AstRawString, *mut Expression>>) {
        ZoneVector::<pair<*const AstRawString, *mut Expression>>::construct_move(
            &raw mut (*this).properties,
            properties,
        );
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
        ObjectBoilerplateDescription: MakeWithIsolateAndBoilerplate<IsolateT>,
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
        IsolateT: Factory<T> + BigintProcessor + ForSandbox + GetAndIncNextUniqueSfiId,
        TaggedSmi: DirectHandle<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString + AllocateRaw,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        Handle<SharedFunctionInfo>: New<Tagged<SharedFunctionInfo>, *mut IsolateT>,
        handles::DirectHandle<UncompiledData>: compiler::New<Tagged<UncompiledData>, IsolateT>,
        Tagged<String>: modules::Handle<IsolateT, String>,
        ProducedPreparseData: Serialize<IsolateT>,
        ExposedTrustedObject: InitAndPublish<IsolateT>,
        Tagged<UncompiledDataWithPreparseData>: DirectHandle<IsolateT, UncompiledDataWithPreparseData>,
        handles::DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        *const SharedFunctionInfo: factory_base::DirectHandle<IsolateT, SharedFunctionInfo>,
        SharedFunctionInfo: CreateAndSetUncompiledData<IsolateT>,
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
        ObjectBoilerplateDescription: MakeWithIsolateAndBoilerplate<IsolateT>,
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
        IsolateT: Factory<T> + BigintProcessor + ForSandbox + GetAndIncNextUniqueSfiId,
        TaggedSmi: DirectHandle<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString + AllocateRaw,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        Handle<SharedFunctionInfo>: New<Tagged<SharedFunctionInfo>, *mut IsolateT>,
        handles::DirectHandle<UncompiledData>: compiler::New<Tagged<UncompiledData>, IsolateT>,
        Tagged<String>: modules::Handle<IsolateT, String>,
        ProducedPreparseData: Serialize<IsolateT>,
        ExposedTrustedObject: InitAndPublish<IsolateT>,
        Tagged<UncompiledDataWithPreparseData>: DirectHandle<IsolateT, UncompiledDataWithPreparseData>,
        handles::DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        *const SharedFunctionInfo: factory_base::DirectHandle<IsolateT, SharedFunctionInfo>,
        SharedFunctionInfo: CreateAndSetUncompiledData<IsolateT>,
    {
        if !(*this).boilerplate_description.base.is_null() {
            return;
        }
        let prop_sz =
            ZoneVector::<pair<*const AstRawString, *mut Expression>>::size(&raw const (*this).properties) as u32;
        let boilerplate_description = FactoryBase::<T>::new_object_boilerplate_description::<IsolateT>(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            prop_sz,
            prop_sz,
        );
        let mut position: i32 = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<pair<*const AstRawString, *mut Expression>>::size(&raw const (*this).properties) {
            let pair =
                *ZoneVector::<pair<*const AstRawString, *mut Expression>>::at_mut(&raw mut (*this).properties, i);
            let key_str = pair.first;
            let key = handles::DirectHandle::<InternalizedString>::from_handle(AstRawString::string(key_str));
            let value = Self::get_boilerplate_value::<IsolateT, T>(pair.second, isolate, script);
            ObjectBoilerplateDescription::set_key_value(
                boilerplate_description.arrow().arrow(),
                position,
                TaggedUnionInternalizedString::from_tagged::<InternalizedString>(key.deref()),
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
    ) -> handles::DirectHandle<Object>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        TaggedSmi: DirectHandle<IsolateT, Smi>,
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
        IsolateT: Factory<T> + BigintProcessor + ForSandbox + GetAndIncNextUniqueSfiId,
        T: AllocationTypeForInPlaceInternalizableString + AllocateRaw,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        Handle<SharedFunctionInfo>: New<Tagged<SharedFunctionInfo>, *mut IsolateT>,
        handles::DirectHandle<UncompiledData>: compiler::New<Tagged<UncompiledData>, IsolateT>,
        Tagged<String>: modules::Handle<IsolateT, String>,
        ProducedPreparseData: Serialize<IsolateT>,
        ExposedTrustedObject: InitAndPublish<IsolateT>,
        Tagged<UncompiledDataWithPreparseData>: DirectHandle<IsolateT, UncompiledDataWithPreparseData>,
        handles::DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        *const SharedFunctionInfo: factory_base::DirectHandle<IsolateT, SharedFunctionInfo>,
        SharedFunctionInfo: CreateAndSetUncompiledData<IsolateT>,
    {
        if (*expression).base.is_literal() {
            return Literal::build_value::<IsolateT, T>(AstNode::as_literal_mut(expression as *mut AstNode), isolate);
        }
        if (*expression).base.is_function_literal() {
            let shared_info = Compiler::get_shared_function_info::<IsolateT, T>(
                AstNode::as_function_literal_mut(expression as *mut AstNode),
                handles::DirectHandle::<Script>::from_handle(script),
                isolate,
            );
            return handles::DirectHandle::from_direct_handle_shared_function_info(shared_info);
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn properties(this: *mut Self) -> *const ZoneVector<pair<*const AstRawString, *mut Expression>> {
        &raw const (*this).properties
    }
}
