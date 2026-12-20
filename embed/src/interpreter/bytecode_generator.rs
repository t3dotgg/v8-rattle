// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-generator.cc, src/interpreter/bytecode-generator.h
// What libv8.so has in another form than src/interpreter/bytecode_generator.rs, or alone.

use super::*;
use crate::include::v8_extension::ExtensionVtable;
use crate::src::handles::handles::{New, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory;
use crate::src::objects::name::Name;

impl TopLevelDeclarationsBuilder {
    #[inline]
    pub unsafe fn allocate_declarations<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        info: *mut UnoptimizedCompilationInfo,
        generator: *mut BytecodeGenerator,
        script: Handle<Script>,
        isolate: *mut IsolateT,
    ) -> Handle<FixedArray>
    where
        FactoryBase<T>: NewFixedArray
            + ReadOnlyRoots
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>
            + EmptyString
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>,
        IsolateT: Factory<T> + ForSandbox + GetAndIncNextUniqueSfiId,
        Handle<SharedFunctionInfo>: New<Tagged<SharedFunctionInfo>, *mut IsolateT>,
        DirectHandle<UncompiledData>: compiler::New<Tagged<UncompiledData>, IsolateT>,
        Tagged<String>: modules::Handle<IsolateT, String>,
        ProducedPreparseData: Serialize<IsolateT>,
        ExposedTrustedObject: InitAndPublish<IsolateT>,
        Tagged<UncompiledDataWithPreparseData>: ast::DirectHandle<IsolateT, UncompiledDataWithPreparseData>,
        DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        T: AllocateRaw + AllocationTypeForInPlaceInternalizableString,
        *const SharedFunctionInfo: factory_base::DirectHandle<IsolateT, SharedFunctionInfo>,
        SharedFunctionInfo: CreateAndSetUncompiledData<IsolateT>,
    {
        let data = <FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            (*this).entry_slots as u32,
            AllocationType::Old,
            AllocationHint::new(),
        );
        let mut array_index: u32 = 0;
        if Scope::is_module_scope(UnoptimizedCompilationInfo::scope(info) as *const Scope) {
            let range = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin = <ThreadedListBase<Declaration>>::begin_mut(range);
            let end = <ThreadedListBase<Declaration>>::end_mut(range);
            while !begin.eq(end) {
                'next: {
                    let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if !matches!(Variable::location(var), VariableLocation::MODULE) {
                        break 'next;
                    }
                    if (*decl).base.is_function_declaration() {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = Compiler::get_shared_function_info::<IsolateT, T>(
                            f,
                            DirectHandle::<Script>::from_handle(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::set_value(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::get_new_closure_slot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    } else if Variable::is_export(var) && Variable::binding_needs_init(var) {
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
            }
        } else {
            let range = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin = <ThreadedListBase<Declaration>>::begin_mut(range);
            let end = <ThreadedListBase<Declaration>>::end_mut(range);
            while !begin.eq(end) {
                'next: {
                    let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if !matches!(Variable::location(var), VariableLocation::UNALLOCATED) {
                        break 'next;
                    }
                    if (*decl).base.is_variable_declaration() {
                        <TaggedArrayBase<FixedArray, Object>>::set_value(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            TaggedObject::from_tagged_impl(
                                AstRawString::string(Variable::raw_name(var)).deref().base.base,
                            ),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                    } else {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = Compiler::get_shared_function_info::<IsolateT, T>(
                            f,
                            DirectHandle::<Script>::from_handle(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::set_value(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::get_new_closure_slot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
            }
        }
        data
    }
}

rt::forward!(BytecodeGeneratorCurrentScope as New<*mut BytecodeGenerator, *mut Scope>: new(generator: *mut BytecodeGenerator, scope: *mut Scope) -> Self = Self::new);

impl BytecodeGenerator {
    pub unsafe fn finalize_bytecode<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        script: Handle<Script>,
    ) -> Handle<BytecodeArray>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        Self: AllocateDeferredConstants<IsolateT>,
        T: AllocateRaw + AllocationTypeForInPlaceInternalizableString,
        FactoryBase<T>: ReadOnlyRoots
            + Isolate<IsolateT>
            + NewTrustedByteArray
            + NewTrustedFixedArray
            + TheHoleValue
            + EmptyString
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + NewNumber
            + AllocateRawWithImmortalMap
            + EmptyFixedArray
            + IteratorSymbol
            + NanValue,
        *const CoverageInfo: factory_base::Handle<IsolateT, CoverageInfo>,
        IsolateT: Factory<T> + BigintProcessor + RootsTable + ForSandbox,
        TaggedSmi: modules::Handle<IsolateT, Smi>,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
        *const BytecodeWrapper: factory_base::DirectHandle<IsolateT, BytecodeWrapper>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        Tagged<BytecodeArray>: modules::Handle<IsolateT, BytecodeArray>,
    {
        <Self as AllocateDeferredConstants<IsolateT>>::allocate_deferred_constants(this, isolate, script);
        if !(*this).block_coverage_builder.is_null() {
            let coverage_info = FactoryBase::<T>::new_coverage_info::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                BlockCoverageBuilder::slots((*this).block_coverage_builder),
            );
            UnoptimizedCompilationInfo::set_coverage_info(Self::info(this), coverage_info);
            if V8_FLAGS.trace_block_coverage.to_bool() {
                rt::object!(os = StdoutStream::construct());
                CoverageInfo::coverage_info_print(
                    coverage_info.arrow().arrow(),
                    os as *mut ostream,
                    FunctionLiteral::get_debug_name(UnoptimizedCompilationInfo::literal(Self::info(this))),
                );
            }
        }
        if Self::has_stack_overflow(this) {
            return Handle::new();
        }
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<IsolateT, T>(Self::builder(this), isolate);
        BytecodeArray::set_source_positions_coverage_flags(
            bytecode_array.arrow().arrow(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).coverage_enabled(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).block_coverage_enabled(),
        );
        if (*this).incoming_new_target_or_generator.is_valid() {
            BytecodeArray::set_incoming_new_target_or_generator_register(
                bytecode_array.arrow().arrow(),
                (*this).incoming_new_target_or_generator,
            );
        }
        bytecode_array
    }
}

pub trait AllocateDeferredConstants<IsolateT>: Sized {
    unsafe fn allocate_deferred_constants(this: *mut BytecodeGenerator, isolate: *mut IsolateT, script: Handle<Script>);
}

impl BytecodeGenerator {
    pub unsafe fn allocate_deferred_constants(this: *mut Self, isolate: *mut isolate::Isolate, script: Handle<Script>) {
        if TopLevelDeclarationsBuilder::has_top_level_declaration(Self::top_level_builder(this)) {
            // Build global declaration pair array.
            let declarations = TopLevelDeclarationsBuilder::allocate_declarations::<isolate::Isolate, factory::Factory>(
                Self::top_level_builder(this),
                Self::info(this),
                this,
                script,
                isolate,
            );
            if declarations.base.is_null() {
                Self::set_stack_overflow(this);
                return;
            }
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                TopLevelDeclarationsBuilder::constant_pool_entry(Self::top_level_builder(this)),
                Handle::<Object>::from_handle::<FixedArray>(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(
            ZoneVector::<pair<*mut FunctionLiteral, usize>>::begin_mut(&raw mut (*this).function_literals),
            ZoneVector::<pair<*mut FunctionLiteral, usize>>::end_mut(&raw mut (*this).function_literals),
        ) {
            let expr = literal.first;
            let shared_info = Compiler::get_shared_function_info::<isolate::Isolate, factory::Factory>(
                expr,
                DirectHandle::<Script>::from_handle(script),
                isolate,
            );
            if shared_info.is_null() {
                Self::set_stack_overflow(this);
                return;
            }
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<SharedFunctionInfo>(
                    indirect_handle_with_isolate::<SharedFunctionInfo>(shared_info, isolate),
                ),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(
            ZoneVector::<pair<*mut NativeFunctionLiteral, usize>>::begin_mut(&raw mut (*this).native_function_literals),
            ZoneVector::<pair<*mut NativeFunctionLiteral, usize>>::end_mut(&raw mut (*this).native_function_literals),
        ) {
            // This should only happen for main-thread compilations.
            let expr = literal.first;
            let v8_isolate = isolate as *mut v8_isolate::Isolate;
            // Compute the function template for the native function.
            let object = NativeFunctionLiteral::extension(expr);
            let info: Local<FunctionTemplate> = rt::same_bytes(((**(object as *const *const ExtensionVtable))
                .get_native_function_template)(
                object,
                v8_isolate,
                rt::same_bytes(Utils::to_local_internalized_string(NativeFunctionLiteral::name(expr))),
            ));
            let shared_info = FunctionTemplateInfo::get_or_create_shared_function_info_isolate(
                isolate,
                Utils::open_direct_handle_function_template(Local::<FunctionTemplate>::deref(&raw const info)),
                MaybeDirectHandle::<Name>::from_direct_handle_internalized_string(NativeFunctionLiteral::name(expr)),
            );
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<SharedFunctionInfo>(shared_info),
            );
        }
        for call in rt::values(
            ZoneVector::<pair<*mut Call, *mut Scope>>::begin_mut(&raw mut (*this).eval_calls),
            ZoneVector::<pair<*mut Call, *mut Scope>>::end_mut(&raw mut (*this).eval_calls),
        ) {
            let mut current = <Tagged<ScopeInfo>>::new();
            let index = Call::eval_scope_info_index(call.first) as i32;
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get_with_acquire_load_tag::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(
                Script::infos(script.arrow().arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                index as u32,
                ACQUIRE_LOAD,
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut current as *mut TaggedHeapObject)
            {
                let _cmp = cmp_eq_impl_tagged::<ScopeInfo, ScopeInfo>(current, Scope::scope_info(call.second).deref());
                rt::check!(_cmp, v8_fatal, c"current == *call.second->scope_info()");
            } else {
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value_release_store_tag::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(Script::infos(script.arrow().arrow()).arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, Call::eval_scope_info_index(call.first), TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<ScopeInfo>(make_weak::<ScopeInfo>(Scope::scope_info(call.second).deref())), RELEASE_STORE, DEFAULT_MODE);
            }
        }
        // Build object literal constant properties
        for literal in rt::values(
            ZoneVector::<pair<*mut ObjectLiteralBoilerplateBuilder, usize>>::begin_mut(
                &raw mut (*this).object_literals,
            ),
            ZoneVector::<pair<*mut ObjectLiteralBoilerplateBuilder, usize>>::end_mut(&raw mut (*this).object_literals),
        ) {
            let object_literal_builder = literal.first;
            if ObjectLiteralBoilerplateBuilder::properties_count(object_literal_builder) > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = ObjectLiteralBoilerplateBuilder::get_or_build_boilerplate_description::<
                    isolate::Isolate,
                    factory::Factory,
                >(object_literal_builder, isolate);
                BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                    Self::builder(this),
                    literal.second,
                    Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(constant_properties),
                );
            }
        }
        // Build array literal constant elements
        for literal in rt::values(
            ZoneVector::<pair<*mut ArrayLiteralBoilerplateBuilder, usize>>::begin_mut(&raw mut (*this).array_literals),
            ZoneVector::<pair<*mut ArrayLiteralBoilerplateBuilder, usize>>::end_mut(&raw mut (*this).array_literals),
        ) {
            let array_literal_builder = literal.first;
            let constant_elements = ArrayLiteralBoilerplateBuilder::get_or_build_boilerplate_description::<
                isolate::Isolate,
            >(array_literal_builder, isolate);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<ArrayBoilerplateDescription>(constant_elements),
            );
        }
        // Build class literal boilerplates.
        for literal in rt::values(
            ZoneVector::<pair<*mut ClassLiteral, usize>>::begin_mut(&raw mut (*this).class_literals),
            ZoneVector::<pair<*mut ClassLiteral, usize>>::end_mut(&raw mut (*this).class_literals),
        ) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::make_isolate(isolate, class_literal, AllocationType::Old);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<ClassBoilerplate>(class_boilerplate),
            );
        }
        // Build template literals.
        for literal in rt::values(
            ZoneVector::<pair<*mut GetTemplateObject, usize>>::begin_mut(&raw mut (*this).template_objects),
            ZoneVector::<pair<*mut GetTemplateObject, usize>>::end_mut(&raw mut (*this).template_objects),
        ) {
            let get_template_object = literal.first;
            let description = GetTemplateObject::get_or_build_description_isolate(get_template_object, isolate);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<TemplateObjectDescription>(description),
            );
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(
            ZoneVector::<pair<*mut ProtoAssignmentSeqBuilder, usize>>::begin_mut(&raw mut (*this).proto_assign_seq),
            ZoneVector::<pair<*mut ProtoAssignmentSeqBuilder, usize>>::end_mut(&raw mut (*this).proto_assign_seq),
        ) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = ProtoAssignmentSeqBuilder::get_or_build_boilerplate_description::<
                isolate::Isolate,
                factory::Factory,
            >((*literal).first, isolate, script);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                (*literal).second,
                Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(constant_properties),
            );
        }
    }

    pub unsafe fn allocate_deferred_constants_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        script: Handle<Script>,
    ) {
        if TopLevelDeclarationsBuilder::has_top_level_declaration(Self::top_level_builder(this)) {
            // Build global declaration pair array.
            let declarations = TopLevelDeclarationsBuilder::allocate_declarations::<LocalIsolate, LocalFactory>(
                Self::top_level_builder(this),
                Self::info(this),
                this,
                script,
                isolate,
            );
            if declarations.base.is_null() {
                Self::set_stack_overflow(this);
                return;
            }
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                TopLevelDeclarationsBuilder::constant_pool_entry(Self::top_level_builder(this)),
                Handle::<Object>::from_handle::<FixedArray>(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(
            ZoneVector::<pair<*mut FunctionLiteral, usize>>::begin_mut(&raw mut (*this).function_literals),
            ZoneVector::<pair<*mut FunctionLiteral, usize>>::end_mut(&raw mut (*this).function_literals),
        ) {
            let expr = literal.first;
            let shared_info = Compiler::get_shared_function_info::<LocalIsolate, LocalFactory>(
                expr,
                DirectHandle::<Script>::from_handle(script),
                isolate,
            );
            if shared_info.is_null() {
                Self::set_stack_overflow(this);
                return;
            }
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<SharedFunctionInfo>(indirect_handle_with_isolate_local_isolate::<
                    SharedFunctionInfo,
                >(shared_info, isolate)),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(
            ZoneVector::<pair<*mut NativeFunctionLiteral, usize>>::begin_mut(&raw mut (*this).native_function_literals),
            ZoneVector::<pair<*mut NativeFunctionLiteral, usize>>::end_mut(&raw mut (*this).native_function_literals),
        ) {
            // This should only happen for main-thread compilations.
            let expr = literal.first;
            let v8_isolate = isolate as *mut v8_isolate::Isolate;
            // Compute the function template for the native function.
            let object = NativeFunctionLiteral::extension(expr);
            let info: Local<FunctionTemplate> = rt::same_bytes(((**(object as *const *const ExtensionVtable))
                .get_native_function_template)(
                object,
                v8_isolate,
                rt::same_bytes(Utils::to_local_internalized_string(NativeFunctionLiteral::name(expr))),
            ));
            let shared_info = FunctionTemplateInfo::get_or_create_shared_function_info(
                isolate,
                Utils::open_direct_handle_function_template(Local::<FunctionTemplate>::deref(&raw const info)),
                DirectHandle::<Name>::from_direct_handle_internalized_string(NativeFunctionLiteral::name(expr)),
            );
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<SharedFunctionInfo>(shared_info),
            );
        }
        for call in rt::values(
            ZoneVector::<pair<*mut Call, *mut Scope>>::begin_mut(&raw mut (*this).eval_calls),
            ZoneVector::<pair<*mut Call, *mut Scope>>::end_mut(&raw mut (*this).eval_calls),
        ) {
            let mut current = <Tagged<ScopeInfo>>::new();
            let index = Call::eval_scope_info_index(call.first) as i32;
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get_with_acquire_load_tag::<
                TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(
                Script::infos(script.arrow().arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                index as u32,
                ACQUIRE_LOAD,
            )
            .base
            .get_heap_object_if_weak_weak(&raw mut current as *mut TaggedHeapObject)
            {
                let _cmp = cmp_eq_impl_tagged::<ScopeInfo, ScopeInfo>(current, Scope::scope_info(call.second).deref());
                rt::check!(_cmp, v8_fatal, c"current == *call.second->scope_info()");
            } else {
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value_release_store_tag::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(Script::infos(script.arrow().arrow()).arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, Call::eval_scope_info_index(call.first), TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<ScopeInfo>(make_weak::<ScopeInfo>(Scope::scope_info(call.second).deref())), RELEASE_STORE, DEFAULT_MODE);
            }
        }
        // Build object literal constant properties
        for literal in rt::values(
            ZoneVector::<pair<*mut ObjectLiteralBoilerplateBuilder, usize>>::begin_mut(
                &raw mut (*this).object_literals,
            ),
            ZoneVector::<pair<*mut ObjectLiteralBoilerplateBuilder, usize>>::end_mut(&raw mut (*this).object_literals),
        ) {
            let object_literal_builder = literal.first;
            if ObjectLiteralBoilerplateBuilder::properties_count(object_literal_builder) > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = ObjectLiteralBoilerplateBuilder::get_or_build_boilerplate_description::<
                    LocalIsolate,
                    LocalFactory,
                >(object_literal_builder, isolate);
                BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                    Self::builder(this),
                    literal.second,
                    Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(constant_properties),
                );
            }
        }
        // Build array literal constant elements
        for literal in rt::values(
            ZoneVector::<pair<*mut ArrayLiteralBoilerplateBuilder, usize>>::begin_mut(&raw mut (*this).array_literals),
            ZoneVector::<pair<*mut ArrayLiteralBoilerplateBuilder, usize>>::end_mut(&raw mut (*this).array_literals),
        ) {
            let array_literal_builder = literal.first;
            let constant_elements = ArrayLiteralBoilerplateBuilder::get_or_build_boilerplate_description::<LocalIsolate>(
                array_literal_builder,
                isolate,
            );
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<ArrayBoilerplateDescription>(constant_elements),
            );
        }
        // Build class literal boilerplates.
        for literal in rt::values(
            ZoneVector::<pair<*mut ClassLiteral, usize>>::begin_mut(&raw mut (*this).class_literals),
            ZoneVector::<pair<*mut ClassLiteral, usize>>::end_mut(&raw mut (*this).class_literals),
        ) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::make_local_isolate(isolate, class_literal, AllocationType::Old);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<ClassBoilerplate>(class_boilerplate),
            );
        }
        // Build template literals.
        for literal in rt::values(
            ZoneVector::<pair<*mut GetTemplateObject, usize>>::begin_mut(&raw mut (*this).template_objects),
            ZoneVector::<pair<*mut GetTemplateObject, usize>>::end_mut(&raw mut (*this).template_objects),
        ) {
            let get_template_object = literal.first;
            let description = GetTemplateObject::get_or_build_description_local_isolate(get_template_object, isolate);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<TemplateObjectDescription>(description),
            );
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(
            ZoneVector::<pair<*mut ProtoAssignmentSeqBuilder, usize>>::begin_mut(&raw mut (*this).proto_assign_seq),
            ZoneVector::<pair<*mut ProtoAssignmentSeqBuilder, usize>>::end_mut(&raw mut (*this).proto_assign_seq),
        ) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = ProtoAssignmentSeqBuilder::get_or_build_boilerplate_description::<
                LocalIsolate,
                LocalFactory,
            >((*literal).first, isolate, script);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                (*literal).second,
                Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(constant_properties),
            );
        }
    }
}

rt::forward!(BytecodeGenerator as AllocateDeferredConstants<isolate::Isolate>: allocate_deferred_constants(this: *mut Self, isolate: *mut isolate::Isolate, script: Handle<Script>) = Self::allocate_deferred_constants);

rt::forward!(BytecodeGenerator as AllocateDeferredConstants<LocalIsolate>: allocate_deferred_constants(this: *mut Self, isolate: *mut LocalIsolate, script: Handle<Script>) = Self::allocate_deferred_constants_local_isolate);
