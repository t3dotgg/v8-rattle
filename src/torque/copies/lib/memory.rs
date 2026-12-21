// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h, third_party/libc++/src/include/__memory/unique_temporary_buffer.h

use std::marker::PhantomData;
use crate::imports::__get_deleter;
use crate::lib::functional::function;
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeCallable, HashNodeIdentifier, HashNodeInstanceTypeTree, HashNodeLocalLabel,
    HashNodeLocalValue, HashNodeType, HashNodeUsizeCallable, HashNodeUsizeDeclarable, HashNodeUsizeField,
    HashNodeUsizeString, HashNodeUsizeValue, __hash_node, __hash_node_destructor,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::JsonObject;
use crate::lib::memory::{
    AllocationGuardBlock, AllocationGuardLocationReference, AllocatorDestroyRangeReverse, SHARED_WEAK_COUNT_TYPE_INFO,
    SharedPtrEmplaceVtable, UniquePtrArrayBlockHashNode, UniquePtrArrayBuiltinPointerType, UniquePtrArrayCallable,
    UniquePtrArrayClassTypeHashNode, UniquePtrArrayClassTypeHashValueType, UniquePtrArrayDeclarable,
    UniquePtrArrayExpression, UniquePtrArrayField, UniquePtrArrayField_2, UniquePtrArrayMacro,
    UniquePtrArrayStringHashNode, UniquePtrArrayStringHashValueType_11, UniquePtrArrayStringHashValueType_13,
    UniquePtrArrayStringHashValueType_2, UniquePtrArrayStringHashValueType_6, UniquePtrArrayStringHashValueType_7,
    UniquePtrArrayStringHashValueType_8, UniquePtrArrayTypeVector, UniquePtrArrayTypeVector_2, UniquePtrArrayUnionType,
    UniquePtrArrayUsizeHashValueType_7, UniquePtrArrayValue, UniquePtrBlockAllocator, UniquePtrBlockHashNode,
    UniquePtrBuiltinPointerType, UniquePtrClassType, UniquePtrCppInclude, UniquePtrI32ValueType,
    UniquePtrInstanceTypeTree, UniquePtrItem, UniquePtrLocalLabel, UniquePtrLocalValue, UniquePtrMacro,
    UniquePtrSourceIdTreeNode, UniquePtrSourceIdValueType, UniquePtrStringHashValueTypeDeclarable,
    UniquePtrStringValueTypeExternMacro, UniquePtrTypePtr, UniquePtrUnionType, __destruct_n, __shared_ptr_emplace,
    __shared_weak_count, __temporary_buffer_deleter, allocator, allocator_traits, default_delete, pointer_traits,
    shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::new::{__is_overaligned_for_new, align_val_t};
use crate::lib::optional::{OptionalMoveBaseTypePtr, OptionalStringBasicString, nullopt_t, optional, optional_2};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeDeleterTypeLess, TreeNodeAggregateType, TreeNodeAnnotationParameter, TreeNodeBitFieldStructDeclaration,
    TreeNodeClassType, TreeNodeJsonObject, TreeNodeJsonValue, TreeNodeLocalValue, TreeNodePerFileStreams,
    TreeNodePublishDiagnosticsNotification, TreeNodeSourceIdSet, TreeNodeSourceIdString, TreeNodeSourceIdTorqueMacro,
    TreeNodeSourcePosition, TreeNodeSourcePositionPair, TreeNodeStringBasicStringDefinitionLocation,
    TreeNodeStringBasicStringExternMacro, TreeNodeStringConst, TreeNodeStringMapSourcePosition, TreeNodeSymbolFn,
    TreeNodeSymbolString, TreeNodeVisitResult, __tree_node, __tree_node_destructor,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairI32ConstInstanceTypeTree, PairStringBasicStringDeclarable, __exception_guard_exceptions,
    __make_exception_guard, pair,
};
use crate::lib::vector::{JsonArray, LabelAndTypesVector, TypeVector, vector};
use crate::opaque::{HashValueTypeDeclarable, ValueTypeInstanceTypeTreeI32};
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Annotation, AssertStatement, AssignmentExpression, AssumeTypeImpossibleExpression,
    AstNode, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, BlockStatement, BreakStatement,
    CallExpression, CallMethodExpression, ClassBody, ClassDeclaration, ClassFieldExpression, ConditionalAnnotation,
    ConditionalExpression, ConstDeclaration, ContinueStatement, CppIncludeDeclaration, DebugStatement, Declaration,
    DereferenceExpression, ElementAccessExpression, EnumDescription, EnumDescriptionEntry, Expression,
    ExpressionStatement, ExternConstDeclaration, ExternalBuiltinDeclaration, ExternalMacroDeclaration,
    ExternalRuntimeDeclaration, FieldAccessExpression, FloatingPointLiteralExpression, ForLoopStatement,
    FunctionTypeExpression, GenericCallableDeclaration, GenericTypeDeclaration, GotoStatement, HandlerKind, Identifier,
    IdentifierExpression, IfStatement, IncrementDecrementExpression, InstanceTypeConstraints, IntegerLiteralExpression,
    IntrinsicCallExpression, IntrinsicDeclaration, LabelAndTypes, LogicalAndExpression, LogicalOrExpression,
    NameAndExpression, NamespaceDeclaration, NewExpression, ParameterList, PrecomputedTypeExpression, ReturnStatement,
    SpecializationDeclaration, SpreadExpression, Statement, StatementExpression, StringLiteralExpression,
    StructDeclaration, StructExpression, TailCallStatement, TorqueBuiltinDeclaration, TorqueMacroDeclaration,
    TryHandler, TryLabelExpression, TypeAliasDeclaration, TypeExpression, UnionTypeExpression, VarDeclarationStatement,
    WhileStatement,
};
use crate::src::torque::cfg::{Block, CfgAssembler, ControlFlowGraph};
use crate::src::torque::constants::AbstractTypeFlag;
use crate::src::torque::copies::lib::new::__libcpp_deallocate_unsized;
use crate::src::torque::cpp_builder::{File, FunctionParameter, IncludeGuardScope, TemplateParameter};
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternConstant, ExternMacro, GenericCallable, GenericType, Intrinsic, Macro, Method,
    Namespace, NamespaceConstant, RuntimeFunction, TorqueMacro, TypeAlias,
};
use crate::src::torque::earley_parser::{ParseResult, ParseResultHolderBase, Rule, Symbol};
use crate::src::torque::global_context::{CppInclude, GlobalContext, KytheInlineMetadata};
use crate::src::torque::implementation_visitor::{Binding, BindingsManager, LocalLabel, LocalValue, LocationReference};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{Instruction, InstructionBase};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitField, BitFieldStructType, BuiltinPointerType, ClassType, Field, LabelDeclaration,
    Signature, SpecializationKey, StructType, TopType, Type, TypeChecker, UnionType, VisitResult,
};
use crate::src::torque::utils::Stack;
use rt::{Place as _, Ptr, Text as _};

impl AllocationGuardBlock {
    #[inline]
    pub unsafe fn construct_block(&self, __alloc: allocator<__list_node<Block>>, __n: usize) {
        self.m().__n = __n;
        self.m().__ptr = allocator_traits::allocate_2(self.__alloc.p(), self.__n);
    }
}

impl AllocationGuardLocationReference {
    #[inline]
    pub unsafe fn construct_location_reference(&self, __alloc: allocator<LocationReference>, __n: usize) {
        _ = allocator::<__shared_ptr_emplace<LocationReference>>::new(__alloc);
        self.m().__n = __n;
        self.m().__ptr = allocator_traits::allocate_2(self.__alloc.p(), self.__n);
    }
}

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardBlock) { AllocationGuardBlock::destroy_2(&*this) }
}

impl rt::Destroy for AllocationGuardLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardLocationReference) {
        AllocationGuardLocationReference::destroy_2(&*this)
    }
}

impl allocator_traits<allocator<TreeNodeStringConst>> {
    #[inline]
    pub unsafe fn construct_string_tree_node(
        p1: allocator<TreeNodeStringConst>,
        __p: Ptr<pair<string, string>>,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) {
        __construct_at_ref(__p, __args, __args_2);
    }
}

impl allocator_traits<allocator<TreeNodeJsonValue>> {
    #[inline]
    pub unsafe fn construct_string_value_type(
        p1: allocator<TreeNodeJsonValue>,
        __p: Ptr<pair<string, JsonValue>>,
        __args: Ptr<pair<string, JsonValue>>,
    ) {
        __construct_at_pair(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(__location: Ptr<Ptr<Type>>) -> Ptr<Ptr<Type>> { rt::new_at(__location, Ptr::<Type>::null()) }

#[inline]
pub unsafe fn construct_at_block(
    __location: Ptr<__list_node<Block>>,
    __args: Ptr<__list_node_base<Block>>,
    __args_2: Ptr<__list_node_base<Block>>,
) -> Ptr<__list_node<Block>> {
    rt::new_at(__location, __list_node::new(__args, __args_2))
}

#[inline]
pub unsafe fn construct_at_fn(
    __location: Ptr<function<*mut LocationReference>>,
    __args: Ptr<function<*mut LocationReference>>,
) -> Ptr<function<*mut LocationReference>> {
    rt::new_at(__location, function::new_move(__args))
}

#[inline]
pub unsafe fn construct_at_string_ptr(
    __location: Ptr<pair<string, string>>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) -> Ptr<pair<string, string>> {
    rt::new_at(__location, pair::with_u1_string_ref(__args, __args_2))
}

#[inline]
pub unsafe fn construct_at_string_move(
    __location: Ptr<pair<string, LocalValue>>,
    __args: Ptr<pair<string, LocalValue>>,
) -> Ptr<pair<string, LocalValue>> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_move_2(
    __location: Ptr<pair<string, JsonValue>>,
    __args: Ptr<pair<string, JsonValue>>,
) -> Ptr<pair<string, JsonValue>> {
    rt::new_at(__location, pair::<string, JsonValue>::from_pair_string(__args))
}

#[inline]
pub unsafe fn construct_at_generic_callable(
    __location: Ptr<pair<Ptr<GenericCallable>, string>>,
    __args: Ptr<pair<Ptr<GenericCallable>, string>>,
) -> Ptr<pair<Ptr<GenericCallable>, string>> {
    rt::new_at(__location, pair::new_copy_pair(__args))
}

#[inline]
pub unsafe fn construct_at_string_view(__location: Ptr<string>, __args: string_view) -> Ptr<string> {
    rt::new_at(__location, string::with_string_view(__args, rt::zeroed!(allocator<i8>)))
}

#[inline]
pub unsafe fn construct_at_type_vector(__location: Ptr<TypeVector>, __args: Ptr<TypeVector>) -> Ptr<TypeVector> {
    rt::new_at(__location, TypeVector::new_copy_2(__args))
}

#[inline]
pub unsafe fn construct_at_annotation(__location: Ptr<Annotation>, __args: Ptr<Annotation>) -> Ptr<Annotation> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_local_label(
    __location: Ptr<Binding<LocalLabel>>,
    __args: Ptr<BindingsManager<LocalLabel>>,
    __args_2: Ptr<i8>,
    __args_3: Ptr<LocalLabel>,
) -> Ptr<Binding<LocalLabel>> {
    rt::temp!(t, string);
    __location.construct(
        __args,
        {
            *t.p().m() = string::with_value(__args_2, rt::zeroed!(allocator<i8>));
            t.live()
        },
        __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_bit_field(__location: Ptr<BitField>, __args: Ptr<BitField>) -> Ptr<BitField> {
    rt::new_at(__location, BitField::new_copy(__args))
}

#[inline]
pub unsafe fn construct_at_bool(
    __location: Ptr<Block>,
    __args: Ptr<ControlFlowGraph>,
    __args_2: usize,
    __args_3: Ptr<optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>>,
    __args_4: Ptr<bool>,
) -> Ptr<Block> {
    rt::temp!(t, optional<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>);
    __location.construct(
        __args,
        __args_2,
        {
            t.p().construct_move_optional_move(__args_3);
            t.live()
        },
        *__args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_builtin_pointer_type(
    __location: Ptr<BuiltinPointerType>,
    __args: Ptr<BuiltinPointerType>,
) -> Ptr<BuiltinPointerType> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_cfg_assembler(
    __location: Ptr<CfgAssembler>,
    __args: Ptr<CfgAssembler>,
) -> Ptr<CfgAssembler> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_class_field_expression(
    __location: Ptr<ClassFieldExpression>,
    __args: Ptr<ClassFieldExpression>,
) -> Ptr<ClassFieldExpression> {
    rt::new_at(__location, ClassFieldExpression::new_move(__args))
}

#[inline]
pub unsafe fn construct_at_conditional_annotation(
    __location: Ptr<ConditionalAnnotation>,
    __args: Ptr<ConditionalAnnotation>,
) -> Ptr<ConditionalAnnotation> {
    rt::new_at(__location, ConditionalAnnotation::new_copy(__args))
}

#[inline]
pub unsafe fn construct_at_enum_description_entry(
    __location: Ptr<EnumDescriptionEntry>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) -> Ptr<EnumDescriptionEntry> {
    rt::new_at(
        __location,
        EnumDescriptionEntry::new(
            Ptr::to(&mut rt::scoped(string::new_move(__args)).0),
            Ptr::to(&mut rt::scoped(string::new_copy(__args_2)).0),
        ),
    )
}

#[inline]
pub unsafe fn construct_at_enum_entry(__location: Ptr<EnumEntry>, __args: Ptr<EnumEntry>) -> Ptr<EnumEntry> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_field(__location: Ptr<Field>, __args: Ptr<Field>) -> Ptr<Field> {
    rt::new_at(__location, Field::new_move(__args))
}

#[inline]
pub unsafe fn construct_at_label_declaration(
    __location: Ptr<LabelDeclaration>,
    __args: Ptr<LabelDeclaration>,
) -> Ptr<LabelDeclaration> {
    rt::new_at(__location, LabelDeclaration::new_copy(__args))
}

#[inline]
pub unsafe fn construct_at_location_reference(
    __location: Ptr<LocationReference>,
    __args: Ptr<LocationReference>,
) -> Ptr<LocationReference> {
    __location.construct_copy(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_location_reference_move(
    __location: Ptr<LocationReference>,
    __args: Ptr<LocationReference>,
) -> Ptr<LocationReference> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_signature(__location: Ptr<Signature>, __args: Ptr<Signature>) -> Ptr<Signature> {
    __location.construct_copy(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_signature_move(__location: Ptr<Signature>, __args: Ptr<Signature>) -> Ptr<Signature> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_source_file_map(
    __location: Ptr<SourceFileMap>,
    __args: Ptr<SourceFileMap>,
) -> Ptr<SourceFileMap> {
    rt::new_at(__location, SourceFileMap::new_move(__args))
}

#[inline]
pub unsafe fn construct_at_generic_type(
    __location: Ptr<SpecializationKey<GenericType>>,
    __args: Ptr<SpecializationKey<GenericType>>,
) -> Ptr<SpecializationKey<GenericType>> {
    rt::new_at(__location, SpecializationKey::<GenericType>::new_copy(__args))
}

#[inline]
pub unsafe fn construct_at_union_type(__location: Ptr<UnionType>, __args: Ptr<UnionType>) -> Ptr<UnionType> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_visit_result(__location: Ptr<VisitResult>, __args: Ptr<VisitResult>) -> Ptr<VisitResult> {
    __location.construct_move(__args);
    __location
}

#[inline]
pub unsafe fn construct_at_function_parameter(
    __location: Ptr<FunctionParameter>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
    __args_3: Ptr<string>,
) -> Ptr<FunctionParameter> {
    rt::new_at(
        __location,
        FunctionParameter::new(
            Ptr::to(&mut rt::scoped(string::new_move(__args)).0),
            Ptr::to(&mut rt::scoped(string::new_move(__args_2)).0),
            Ptr::to(&mut rt::scoped(string::new_move(__args_3)).0),
        ),
    )
}

#[inline]
pub unsafe fn construct_at_include_guard_scope(
    __location: Ptr<IncludeGuardScope>,
    __args: Ptr<File>,
    __args_2: Ptr<string>,
) -> Ptr<IncludeGuardScope> {
    rt::temp!(t, string);
    __location.construct(__args, {
        *t.p().m() = string::new_move(__args_2);
        t.live()
    });
    __location
}

#[inline]
pub unsafe fn __construct_at_ref(
    __location: Ptr<pair<string, string>>,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) -> Ptr<pair<string, string>> {
    construct_at_string_ptr(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_pair(
    __location: Ptr<pair<string, JsonValue>>,
    __args: Ptr<pair<string, JsonValue>>,
) -> Ptr<pair<string, JsonValue>> {
    construct_at_string_move_2(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_string(__loc: Ptr<vector<string, allocator<string>>>) { __loc.destroy_4(); }

#[inline]
pub unsafe fn __destroy_at_declaration(__loc: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>) {
    __loc.destroy_3();
}

#[inline]
pub unsafe fn __destroy_at_annotation(__loc: Ptr<Annotation>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_bit_field(__loc: Ptr<BitField>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_block(__loc: Ptr<Block>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_builtin_pointer_type(__loc: Ptr<BuiltinPointerType>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_class_field_expression(__loc: Ptr<ClassFieldExpression>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_conditional_annotation(__loc: Ptr<ConditionalAnnotation>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_cpp_include(__loc: Ptr<CppInclude>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_enum_description_entry(__loc: Ptr<EnumDescriptionEntry>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_enum_description(__loc: Ptr<EnumDescription>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_enum_entry(__loc: Ptr<EnumEntry>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_field(__loc: Ptr<Field>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_kythe_inline_metadata(__loc: Ptr<KytheInlineMetadata>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_instruction(__loc: Ptr<Instruction>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_label_and_types(__loc: Ptr<LabelAndTypes>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_label_declaration(__loc: Ptr<LabelDeclaration>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_location_reference(__loc: Ptr<LocationReference>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_parse_result(__loc: Ptr<ParseResult>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_signature(__loc: Ptr<Signature>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_type_checker(__loc: Ptr<TypeChecker>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_union_type(__loc: Ptr<UnionType>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_visit_result(__loc: Ptr<VisitResult>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_function_parameter(__loc: Ptr<FunctionParameter>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_template_parameter(__loc: Ptr<TemplateParameter>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_json_value(__loc: Ptr<JsonValue>) { __loc.destroy(); }

impl __shared_ptr_emplace<LocationReference> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<LocationReference>, __args: Ptr<LocationReference>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);

        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_VTABLE));
        allocator_traits::<allocator<LocationReference>>::construct_with_arg_2::<
            LocationReference,
            Ptr<LocationReference>,
            _,
            _,
        >(allocator::<LocationReference> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args);
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak_location_reference(&self) {
        let mut tmp: allocator<__shared_ptr_emplace<LocationReference>> =
            allocator::<__shared_ptr_emplace<LocationReference>>::new(allocator::<LocationReference> {
                _empty: 0,
                _of: PhantomData,
            });
        allocator_traits::deallocate_2(tmp.p(), pointer_traits::pointer_to(self.p()), 1);
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<LocationReference>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<LocationReference>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<LocationReference>) {
    (*p0).__on_zero_shared()
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<LocationReference>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<LocationReference>) {
    (*p0).__on_zero_shared_weak_location_reference()
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<LocationReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SHARED_PTR_EMPLACE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: SharedPtrEmplaceVtable::<LocationReference> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

pub static SHARED_PTR_EMPLACE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"NSt4__Cr20__shared_ptr_emplaceB9sqe240000IN2v88internal6torque17LocationReferenceENS_9allocatorIS4_EEEE",
        SHARED_WEAK_COUNT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

impl shared_ptr<LocationReference> {
    #[inline]
    pub unsafe fn __create_with_control_block_location_reference(
        __p: Ptr<LocationReference>,
        __cntrl: Ptr<__shared_ptr_emplace<LocationReference>>,
    ) -> Self {
        let mut r: Self = Self::new();
        let _r = rt::guard(r.p());
        r.__ptr = __p;
        r.__cntrl = __cntrl.cast();
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared

pub unsafe fn __allocate_shared_impl(
    __alloc: allocator<LocationReference>,
    __args: Ptr<LocationReference>,
) -> shared_ptr<LocationReference> {
    rt::local!(guard, AllocationGuardLocationReference);
    guard.construct_location_reference(__alloc, 1);
    let _guard = rt::guard(guard);
    let p = guard.__get();
    p.construct(__alloc, __args);
    let control_block: Ptr<__shared_ptr_emplace<LocationReference>> = guard.__release_ptr();
    <shared_ptr<LocationReference>>::__create_with_control_block_location_reference(
        control_block.__get_elem(),
        control_block,
    )
}

pub unsafe fn allocate_shared(
    __a: allocator<LocationReference>,
    __args: Ptr<LocationReference>,
) -> shared_ptr<LocationReference> {
    __allocate_shared_impl(__a, __args)
}

pub unsafe fn make_shared(__args: Ptr<LocationReference>) -> shared_ptr<LocationReference> {
    allocate_shared(rt::zeroed!(allocator<LocationReference>), __args)
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl(
    __alloc: Ptr<allocator<string>>,
    __first1: reverse_iterator<__wrap_iter<Ptr<string>>>,
    __last1: reverse_iterator<__wrap_iter<Ptr<string>>>,
    mut __first2: Ptr<string>,
) -> Ptr<string> {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>>);
    __make_exception_guard::<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>, _>(
        guard.p(),
        AllocatorDestroyRangeReverse::new(__alloc, destruct_first.p(), __first2.p()),
    );
    let _guard = rt::guard(guard.p());
    while ne_ptr___wrap_iter(__first1, __last1) {
        allocator_traits::<allocator<string>>::construct_with_arg_2::<_, Ptr<string>, _, Ptr<string>>(
            *__alloc,
            __first2,
            __first1.deref(),
        );
        __first1.inc();
        __first2 = __first2.add(1);
    }
    guard.__complete();
    __first2
}

impl default_delete<JsonObject> {
    #[inline]
    pub unsafe fn call_json_object(self, __ptr: Ptr<JsonObject>) {
        if !__ptr.is_null() {
            __ptr.destroy_2();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<JsonArray> {
    #[inline]
    pub unsafe fn call_json_array(self, __ptr: Ptr<JsonArray>) {
        if !__ptr.is_null() {
            __ptr.destroy_4();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<InstanceTypeTree> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InstanceTypeTree>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AbstractType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AbstractType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AbstractTypeDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AbstractTypeDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AggregateType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AggregateType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AssertStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AssertStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AssignmentExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AssignmentExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AssumeTypeImpossibleExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AssumeTypeImpossibleExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<AstNode> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AstNode>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BasicTypeExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BasicTypeExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BitFieldStructDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BitFieldStructDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BitFieldStructType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BitFieldStructType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BlockStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BlockStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<BreakStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BreakStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Builtin> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Builtin>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CallExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CallExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CallMethodExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CallMethodExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ClassBody> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ClassBody>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ClassDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ClassDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ClassType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ClassType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ConditionalExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConditionalExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ConstDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConstDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ContinueStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ContinueStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<CppIncludeDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CppIncludeDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DebugStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DebugStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Declarable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Declarable>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DereferenceExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DereferenceExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ElementAccessExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ElementAccessExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExpressionStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExpressionStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExternConstDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternConstDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExternConstant> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternConstant>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExternMacro> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternMacro>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExternalBuiltinDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalBuiltinDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExternalMacroDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalMacroDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ExternalRuntimeDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalRuntimeDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FieldAccessExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FieldAccessExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FloatingPointLiteralExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FloatingPointLiteralExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ForLoopStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ForLoopStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FunctionTypeExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FunctionTypeExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GenericCallable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GenericCallable>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GenericCallableDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GenericCallableDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GenericType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GenericType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GenericTypeDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GenericTypeDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<GlobalContext> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GlobalContext>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<GotoStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GotoStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Identifier> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Identifier>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IdentifierExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IdentifierExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IfStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IfStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IncrementDecrementExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementDecrementExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InstructionBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InstructionBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IntegerLiteralExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IntegerLiteralExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Intrinsic> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Intrinsic>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IntrinsicCallExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IntrinsicCallExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<IntrinsicDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IntrinsicDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LogicalAndExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LogicalAndExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LogicalOrExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LogicalOrExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Method> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Method>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Namespace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Namespace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NamespaceConstant> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NamespaceConstant>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NamespaceDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NamespaceDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<NewExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NewExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ParseResultHolderBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParseResultHolderBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<PrecomputedTypeExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PrecomputedTypeExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ReturnStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ReturnStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Rule> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Rule>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<RuntimeFunction> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RuntimeFunction>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SpecializationDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SpecializationDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<SpreadExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SpreadExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StatementExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StatementExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StringLiteralExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StringLiteralExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StructDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StructDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StructExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StructExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<StructType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StructType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Symbol> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Symbol>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<TailCallStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TailCallStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TopType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TopType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TorqueBuiltinDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TorqueBuiltinDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TorqueMacro> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TorqueMacro>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TorqueMacroDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TorqueMacroDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TryHandler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TryHandler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TryLabelExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TryLabelExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<Type> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Type>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TypeAlias> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TypeAlias>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TypeAliasDeclaration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TypeAliasDeclaration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TypeOracle> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TypeOracle>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<UnionTypeExpression> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnionTypeExpression>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<VarDeclarationStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<VarDeclarationStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WhileStatement> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WhileStatement>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl unique_ptr<AstNode, default_delete<AstNode>> {
    #[inline]
    pub unsafe fn from_unique_ptr_assume_type_impossible_expression(
        __u: Ptr<unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_break_statement(
        __u: Ptr<unique_ptr<BreakStatement, default_delete<BreakStatement>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_conditional_expression(
        __u: Ptr<unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_const_declaration(
        __u: Ptr<unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_continue_statement(
        __u: Ptr<unique_ptr<ContinueStatement, default_delete<ContinueStatement>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_debug_statement(
        __u: Ptr<unique_ptr<DebugStatement, default_delete<DebugStatement>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_dereference_expression(
        __u: Ptr<unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_element_access_expression(
        __u: Ptr<unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_expression_statement(
        __u: Ptr<unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_field_access_expression(
        __u: Ptr<unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_floating_point_literal_expression(
        __u: Ptr<unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_increment_decrement_expression(
        __u: Ptr<unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_integer_literal_expression(
        __u: Ptr<unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_logical_and_expression(
        __u: Ptr<unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_logical_or_expression(
        __u: Ptr<unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_precomputed_type_expression(
        __u: Ptr<unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_return_statement(
        __u: Ptr<unique_ptr<ReturnStatement, default_delete<ReturnStatement>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_spread_expression(
        __u: Ptr<unique_ptr<SpreadExpression, default_delete<SpreadExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_statement_expression(
        __u: Ptr<unique_ptr<StatementExpression, default_delete<StatementExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_string_literal_expression(
        __u: Ptr<unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tail_call_statement(
        __u: Ptr<unique_ptr<TailCallStatement, default_delete<TailCallStatement>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_try_label_expression(
        __u: Ptr<unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_type_alias_declaration(
        __u: Ptr<unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_union_type_expression(
        __u: Ptr<unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_while_statement(
        __u: Ptr<unique_ptr<WhileStatement, default_delete<WhileStatement>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<AstNode>::new(*__u.get_deleter());
        this
    }
}

impl unique_ptr_2<__tree_node<Ptr<Type>, Ptr<Type>>, TreeDeleterTypeLess> {
    #[inline]
    pub unsafe fn destroy_type(&self) { self.reset_type(Ptr::null()); }

    #[inline]
    pub unsafe fn reset_type(&self, __p: Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>) {
        let tmp = self.__ptr;
        self.m().__ptr = __p;
        if !tmp.is_null() {
            self.__deleter.call_3(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr_2<Ptr<ExternMacro>, Ptr<__destruct_n>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<Ptr<ExternMacro>, Ptr<__destruct_n>>) {
        <unique_ptr_2<Ptr<ExternMacro>, Ptr<__destruct_n>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<Ptr<ExternMacro>, __temporary_buffer_deleter<Ptr<ExternMacro>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<Ptr<ExternMacro>, __temporary_buffer_deleter<Ptr<ExternMacro>>>) {
        <unique_ptr_2<Ptr<ExternMacro>, __temporary_buffer_deleter<Ptr<ExternMacro>>>>::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassType) { UniquePtrClassType::destroy_5(&*this) }
}

rt::leads!(UniquePtrClassType => __hash_node<Ptr<ClassType>, Ptr<ClassType>>, |this| this.arrow());

impl rt::Destroy for UniquePtrMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMacro) { UniquePtrMacro::destroy_5(&*this) }
}

rt::leads!(UniquePtrMacro => __hash_node<Ptr<Macro>, Ptr<Macro>>, |this| this.arrow());

impl rt::Destroy
    for unique_ptr_2<HashNodeInstanceTypeTree, __hash_node_destructor<allocator<HashNodeInstanceTypeTree>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInstanceTypeTree, __hash_node_destructor<allocator<HashNodeInstanceTypeTree>>>,
    ) {
        <unique_ptr_2<HashNodeInstanceTypeTree, __hash_node_destructor<allocator<HashNodeInstanceTypeTree>>>>::destroy_5(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeInstanceTypeTree, __hash_node_destructor<allocator<HashNodeInstanceTypeTree>>> => HashNodeInstanceTypeTree, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeDeclarable, __hash_node_destructor<allocator<HashNodeUsizeDeclarable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeDeclarable, __hash_node_destructor<allocator<HashNodeUsizeDeclarable>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeDeclarable, __hash_node_destructor<allocator<HashNodeUsizeDeclarable>>>>::destroy_5(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeDeclarable, __hash_node_destructor<allocator<HashNodeUsizeDeclarable>>> => HashNodeUsizeDeclarable, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeIdentifier, __hash_node_destructor<allocator<HashNodeIdentifier>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeIdentifier, __hash_node_destructor<allocator<HashNodeIdentifier>>>,
    ) {
        <unique_ptr_2<HashNodeIdentifier, __hash_node_destructor<allocator<HashNodeIdentifier>>>>::destroy_5(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeIdentifier, __hash_node_destructor<allocator<HashNodeIdentifier>>> => HashNodeIdentifier, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeField, __hash_node_destructor<allocator<HashNodeUsizeField>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeField, __hash_node_destructor<allocator<HashNodeUsizeField>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeField, __hash_node_destructor<allocator<HashNodeUsizeField>>>>::destroy_5(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeField, __hash_node_destructor<allocator<HashNodeUsizeField>>> => HashNodeUsizeField, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeValue, __hash_node_destructor<allocator<HashNodeUsizeValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeValue, __hash_node_destructor<allocator<HashNodeUsizeValue>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeValue, __hash_node_destructor<allocator<HashNodeUsizeValue>>>>::destroy_5(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeValue, __hash_node_destructor<allocator<HashNodeUsizeValue>>> => HashNodeUsizeValue, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>,
    ) {
        <unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>>::destroy_4(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>> => HashNodeBoolString, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeLocalLabel, __hash_node_destructor<allocator<HashNodeLocalLabel>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeLocalLabel, __hash_node_destructor<allocator<HashNodeLocalLabel>>>,
    ) {
        <unique_ptr_2<HashNodeLocalLabel, __hash_node_destructor<allocator<HashNodeLocalLabel>>>>::destroy_4(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeLocalLabel, __hash_node_destructor<allocator<HashNodeLocalLabel>>> => HashNodeLocalLabel, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeLocalValue, __hash_node_destructor<allocator<HashNodeLocalValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeLocalValue, __hash_node_destructor<allocator<HashNodeLocalValue>>>,
    ) {
        <unique_ptr_2<HashNodeLocalValue, __hash_node_destructor<allocator<HashNodeLocalValue>>>>::destroy_4(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeLocalValue, __hash_node_destructor<allocator<HashNodeLocalValue>>> => HashNodeLocalValue, |this| this.arrow());

impl rt::Destroy for UniquePtrStringHashValueTypeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeDeclarable) {
        UniquePtrStringHashValueTypeDeclarable::destroy_4(&*this)
    }
}

rt::leads!(UniquePtrStringHashValueTypeDeclarable => __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>>>::destroy_4(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>> => HashNodeUsizeString, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeType, __hash_node_destructor<allocator<HashNodeType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeType, __hash_node_destructor<allocator<HashNodeType>>>) {
        <unique_ptr_2<HashNodeType, __hash_node_destructor<allocator<HashNodeType>>>>::destroy_4(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeType, __hash_node_destructor<allocator<HashNodeType>>> => HashNodeType, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeCallable, __hash_node_destructor<allocator<HashNodeCallable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeCallable, __hash_node_destructor<allocator<HashNodeCallable>>>) {
        <unique_ptr_2<HashNodeCallable, __hash_node_destructor<allocator<HashNodeCallable>>>>::destroy_4(&*this)
    }
}

rt::leads!(unique_ptr_2<HashNodeCallable, __hash_node_destructor<allocator<HashNodeCallable>>> => HashNodeCallable, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::destroy_5(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>> => HashNodeUsizeCallable, |this| this.arrow());

impl rt::Destroy for UniquePtrBlockHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockHashNode) { UniquePtrBlockHashNode::destroy_5(&*this) }
}

rt::leads!(UniquePtrBlockHashNode => __hash_node<Ptr<Block>, Ptr<Block>>, |this| this.arrow());

impl rt::Destroy for UniquePtrBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinPointerType) { UniquePtrBuiltinPointerType::destroy_4(&*this) }
}

rt::leads!(UniquePtrBuiltinPointerType => __hash_node<BuiltinPointerType, BuiltinPointerType>, |this| this.arrow());

impl rt::Destroy for UniquePtrUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnionType) { UniquePtrUnionType::destroy_4(&*this) }
}

rt::leads!(UniquePtrUnionType => __hash_node<UnionType, UnionType>, |this| this.arrow());

impl rt::Destroy for UniquePtrItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrItem) { UniquePtrItem::destroy_5(&*this) }
}

impl rt::Destroy for unique_ptr_2<__tree_node<Ptr<Type>, Ptr<Type>>, TreeDeleterTypeLess> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<__tree_node<Ptr<Type>, Ptr<Type>>, TreeDeleterTypeLess>) {
        <unique_ptr_2<__tree_node<Ptr<Type>, Ptr<Type>>, TreeDeleterTypeLess>>::destroy_type(&*this)
    }
}

impl rt::Destroy for UniquePtrTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypePtr) { UniquePtrTypePtr::destroy_5(&*this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSymbolFn, __tree_node_destructor<allocator<TreeNodeSymbolFn>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeSymbolFn, __tree_node_destructor<allocator<TreeNodeSymbolFn>>>) {
        <unique_ptr_2<TreeNodeSymbolFn, __tree_node_destructor<allocator<TreeNodeSymbolFn>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeStringBasicStringExternMacro,
        __tree_node_destructor<allocator<TreeNodeStringBasicStringExternMacro>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeStringBasicStringExternMacro,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringExternMacro>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeStringBasicStringExternMacro,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringExternMacro>>,
        >>::destroy_4(&*this)
    }
}

impl rt::Destroy for UniquePtrI32ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueType) { UniquePtrI32ValueType::destroy_4(&*this) }
}

rt::leads!(UniquePtrI32ValueType => __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeJsonObject, __tree_node_destructor<allocator<TreeNodeJsonObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeJsonObject, __tree_node_destructor<allocator<TreeNodeJsonObject>>>,
    ) {
        <unique_ptr_2<TreeNodeJsonObject, __tree_node_destructor<allocator<TreeNodeJsonObject>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeAggregateType, __tree_node_destructor<allocator<TreeNodeAggregateType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeAggregateType, __tree_node_destructor<allocator<TreeNodeAggregateType>>>,
    ) {
        <unique_ptr_2<TreeNodeAggregateType, __tree_node_destructor<allocator<TreeNodeAggregateType>>>>::destroy_4(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeClassType, __tree_node_destructor<allocator<TreeNodeClassType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeClassType, __tree_node_destructor<allocator<TreeNodeClassType>>>,
    ) {
        <unique_ptr_2<TreeNodeClassType, __tree_node_destructor<allocator<TreeNodeClassType>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeStringMapSourcePosition,
        __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeStringMapSourcePosition,
            __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeStringMapSourcePosition,
            __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
        >>::destroy_4(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeAnnotationParameter,
            __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeExternMacro) {
        UniquePtrStringValueTypeExternMacro::destroy_4(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeBitFieldStructDeclaration,
        __tree_node_destructor<allocator<TreeNodeBitFieldStructDeclaration>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeBitFieldStructDeclaration,
            __tree_node_destructor<allocator<TreeNodeBitFieldStructDeclaration>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeBitFieldStructDeclaration,
            __tree_node_destructor<allocator<TreeNodeBitFieldStructDeclaration>>,
        >>::destroy_4(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>>,
    ) {
        <unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSourceIdString, __tree_node_destructor<allocator<TreeNodeSourceIdString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSourceIdString, __tree_node_destructor<allocator<TreeNodeSourceIdString>>>,
    ) {
        <unique_ptr_2<TreeNodeSourceIdString, __tree_node_destructor<allocator<TreeNodeSourceIdString>>>>::destroy_4(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSourcePosition, __tree_node_destructor<allocator<TreeNodeSourcePosition>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSourcePosition, __tree_node_destructor<allocator<TreeNodeSourcePosition>>>,
    ) {
        <unique_ptr_2<TreeNodeSourcePosition, __tree_node_destructor<allocator<TreeNodeSourcePosition>>>>::destroy_4(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSymbolString, __tree_node_destructor<allocator<TreeNodeSymbolString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSymbolString, __tree_node_destructor<allocator<TreeNodeSymbolString>>>,
    ) {
        <unique_ptr_2<TreeNodeSymbolString, __tree_node_destructor<allocator<TreeNodeSymbolString>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeVisitResult, __tree_node_destructor<allocator<TreeNodeVisitResult>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeVisitResult, __tree_node_destructor<allocator<TreeNodeVisitResult>>>,
    ) {
        <unique_ptr_2<TreeNodeVisitResult, __tree_node_destructor<allocator<TreeNodeVisitResult>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>,
    ) {
        <unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for UniquePtrInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstanceTypeTree) { UniquePtrInstanceTypeTree::destroy_4(&*this) }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeStringBasicStringDefinitionLocation,
        __tree_node_destructor<allocator<TreeNodeStringBasicStringDefinitionLocation>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeStringBasicStringDefinitionLocation,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringDefinitionLocation>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeStringBasicStringDefinitionLocation,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringDefinitionLocation>>,
        >>::destroy_4(&*this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>>,
    ) {
        <unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeSourcePositionPair, __tree_node_destructor<allocator<TreeNodeSourcePositionPair>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSourcePositionPair,
            __tree_node_destructor<allocator<TreeNodeSourcePositionPair>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeSourcePositionPair, __tree_node_destructor<allocator<TreeNodeSourcePositionPair>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for UniquePtrSourceIdValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdValueType) { UniquePtrSourceIdValueType::destroy_4(&*this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodePerFileStreams, __tree_node_destructor<allocator<TreeNodePerFileStreams>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePerFileStreams, __tree_node_destructor<allocator<TreeNodePerFileStreams>>>,
    ) {
        <unique_ptr_2<TreeNodePerFileStreams, __tree_node_destructor<allocator<TreeNodePerFileStreams>>>>::destroy_4(
            &*this,
        )
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodePublishDiagnosticsNotification,
        __tree_node_destructor<allocator<TreeNodePublishDiagnosticsNotification>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodePublishDiagnosticsNotification,
            __tree_node_destructor<allocator<TreeNodePublishDiagnosticsNotification>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodePublishDiagnosticsNotification,
            __tree_node_destructor<allocator<TreeNodePublishDiagnosticsNotification>>,
        >>::destroy_4(&*this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeSourceIdTorqueMacro, __tree_node_destructor<allocator<TreeNodeSourceIdTorqueMacro>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSourceIdTorqueMacro,
            __tree_node_destructor<allocator<TreeNodeSourceIdTorqueMacro>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeSourceIdTorqueMacro, __tree_node_destructor<allocator<TreeNodeSourceIdTorqueMacro>>>>::destroy_5(&*this)
    }
}

impl rt::Destroy for UniquePtrCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCppInclude) { UniquePtrCppInclude::destroy_4(&*this) }
}

impl rt::Destroy for UniquePtrSourceIdTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdTreeNode) { UniquePtrSourceIdTreeNode::destroy_5(&*this) }
}

impl rt::Destroy for unique_ptr<JsonObject, default_delete<JsonObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JsonObject, default_delete<JsonObject>>) {
        unique_ptr::<JsonObject, default_delete<JsonObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<JsonArray, default_delete<JsonArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JsonArray, default_delete<JsonArray>>) {
        unique_ptr::<JsonArray, default_delete<JsonArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>) {
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AbstractType, default_delete<AbstractType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AbstractType, default_delete<AbstractType>>) {
        unique_ptr::<AbstractType, default_delete<AbstractType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>>) {
        unique_ptr::<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<AggregateType, default_delete<AggregateType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AggregateType, default_delete<AggregateType>>) {
        unique_ptr::<AggregateType, default_delete<AggregateType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AssertStatement, default_delete<AssertStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssertStatement, default_delete<AssertStatement>>) {
        unique_ptr::<AssertStatement, default_delete<AssertStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>>) {
        unique_ptr::<AssignmentExpression, default_delete<AssignmentExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>,
    ) {
        unique_ptr::<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<AstNode, default_delete<AstNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AstNode, default_delete<AstNode>>) {
        unique_ptr::<AstNode, default_delete<AstNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BasicTypeExpression, default_delete<BasicTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BasicTypeExpression, default_delete<BasicTypeExpression>>) {
        unique_ptr::<BasicTypeExpression, default_delete<BasicTypeExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocalLabel) {
        let _hidden = rt::hide_thrown();
        UniquePtrLocalLabel::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocalValue) {
        let _hidden = rt::hide_thrown();
        UniquePtrLocalValue::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>>) {
        unique_ptr::<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>) {
        unique_ptr::<BitFieldStructType, default_delete<BitFieldStructType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrBlockAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockAllocator) { UniquePtrBlockAllocator::destroy_3(&*this) }
}

impl rt::Destroy for unique_ptr<BlockStatement, default_delete<BlockStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BlockStatement, default_delete<BlockStatement>>) {
        unique_ptr::<BlockStatement, default_delete<BlockStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<BreakStatement, default_delete<BreakStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BreakStatement, default_delete<BreakStatement>>) {
        unique_ptr::<BreakStatement, default_delete<BreakStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Builtin, default_delete<Builtin>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Builtin, default_delete<Builtin>>) {
        unique_ptr::<Builtin, default_delete<Builtin>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CallExpression, default_delete<CallExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallExpression, default_delete<CallExpression>>) {
        unique_ptr::<CallExpression, default_delete<CallExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CallMethodExpression, default_delete<CallMethodExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallMethodExpression, default_delete<CallMethodExpression>>) {
        unique_ptr::<CallMethodExpression, default_delete<CallMethodExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ClassBody, default_delete<ClassBody>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClassBody, default_delete<ClassBody>>) {
        unique_ptr::<ClassBody, default_delete<ClassBody>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ClassDeclaration, default_delete<ClassDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClassDeclaration, default_delete<ClassDeclaration>>) {
        unique_ptr::<ClassDeclaration, default_delete<ClassDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ClassType, default_delete<ClassType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClassType, default_delete<ClassType>>) {
        unique_ptr::<ClassType, default_delete<ClassType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>) {
        unique_ptr::<ConditionalExpression, default_delete<ConditionalExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>) {
        unique_ptr::<ConstDeclaration, default_delete<ConstDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ContinueStatement, default_delete<ContinueStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ContinueStatement, default_delete<ContinueStatement>>) {
        unique_ptr::<ContinueStatement, default_delete<ContinueStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CppIncludeDeclaration, default_delete<CppIncludeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CppIncludeDeclaration, default_delete<CppIncludeDeclaration>>) {
        unique_ptr::<CppIncludeDeclaration, default_delete<CppIncludeDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DebugStatement, default_delete<DebugStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugStatement, default_delete<DebugStatement>>) {
        unique_ptr::<DebugStatement, default_delete<DebugStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Declarable, default_delete<Declarable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Declarable, default_delete<Declarable>>) {
        unique_ptr::<Declarable, default_delete<Declarable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>>) {
        unique_ptr::<DereferenceExpression, default_delete<DereferenceExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>>) {
        unique_ptr::<ElementAccessExpression, default_delete<ElementAccessExpression>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>>) {
        unique_ptr::<ExpressionStatement, default_delete<ExpressionStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternConstDeclaration, default_delete<ExternConstDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternConstDeclaration, default_delete<ExternConstDeclaration>>) {
        unique_ptr::<ExternConstDeclaration, default_delete<ExternConstDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternConstant, default_delete<ExternConstant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternConstant, default_delete<ExternConstant>>) {
        unique_ptr::<ExternConstant, default_delete<ExternConstant>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternMacro, default_delete<ExternMacro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternMacro, default_delete<ExternMacro>>) {
        unique_ptr::<ExternMacro, default_delete<ExternMacro>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>>) {
        unique_ptr::<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>>) {
        unique_ptr::<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>>) {
        unique_ptr::<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>>) {
        unique_ptr::<FieldAccessExpression, default_delete<FieldAccessExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>,
    ) {
        unique_ptr::<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<ForLoopStatement, default_delete<ForLoopStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ForLoopStatement, default_delete<ForLoopStatement>>) {
        unique_ptr::<ForLoopStatement, default_delete<ForLoopStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FunctionTypeExpression, default_delete<FunctionTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionTypeExpression, default_delete<FunctionTypeExpression>>) {
        unique_ptr::<FunctionTypeExpression, default_delete<FunctionTypeExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GenericCallable, default_delete<GenericCallable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericCallable, default_delete<GenericCallable>>) {
        unique_ptr::<GenericCallable, default_delete<GenericCallable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GenericCallableDeclaration, default_delete<GenericCallableDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericCallableDeclaration, default_delete<GenericCallableDeclaration>>) {
        unique_ptr::<GenericCallableDeclaration, default_delete<GenericCallableDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<GenericType, default_delete<GenericType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericType, default_delete<GenericType>>) {
        unique_ptr::<GenericType, default_delete<GenericType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GenericTypeDeclaration, default_delete<GenericTypeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericTypeDeclaration, default_delete<GenericTypeDeclaration>>) {
        unique_ptr::<GenericTypeDeclaration, default_delete<GenericTypeDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GlobalContext, default_delete<GlobalContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GlobalContext, default_delete<GlobalContext>>) {
        unique_ptr::<GlobalContext, default_delete<GlobalContext>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<GotoStatement, default_delete<GotoStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GotoStatement, default_delete<GotoStatement>>) {
        unique_ptr::<GotoStatement, default_delete<GotoStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Identifier, default_delete<Identifier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Identifier, default_delete<Identifier>>) {
        unique_ptr::<Identifier, default_delete<Identifier>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>>) {
        unique_ptr::<IdentifierExpression, default_delete<IdentifierExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IfStatement, default_delete<IfStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IfStatement, default_delete<IfStatement>>) {
        unique_ptr::<IfStatement, default_delete<IfStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>,
    ) {
        unique_ptr::<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<InstructionBase, default_delete<InstructionBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InstructionBase, default_delete<InstructionBase>>) {
        unique_ptr::<InstructionBase, default_delete<InstructionBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>) {
        unique_ptr::<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<Intrinsic, default_delete<Intrinsic>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Intrinsic, default_delete<Intrinsic>>) {
        unique_ptr::<Intrinsic, default_delete<Intrinsic>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<IntrinsicCallExpression, default_delete<IntrinsicCallExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IntrinsicCallExpression, default_delete<IntrinsicCallExpression>>) {
        unique_ptr::<IntrinsicCallExpression, default_delete<IntrinsicCallExpression>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>>) {
        unique_ptr::<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>>) {
        unique_ptr::<LogicalAndExpression, default_delete<LogicalAndExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>>) {
        unique_ptr::<LogicalOrExpression, default_delete<LogicalOrExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Method, default_delete<Method>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Method, default_delete<Method>>) {
        unique_ptr::<Method, default_delete<Method>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Namespace, default_delete<Namespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Namespace, default_delete<Namespace>>) {
        unique_ptr::<Namespace, default_delete<Namespace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NamespaceConstant, default_delete<NamespaceConstant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NamespaceConstant, default_delete<NamespaceConstant>>) {
        unique_ptr::<NamespaceConstant, default_delete<NamespaceConstant>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NamespaceDeclaration, default_delete<NamespaceDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NamespaceDeclaration, default_delete<NamespaceDeclaration>>) {
        unique_ptr::<NamespaceDeclaration, default_delete<NamespaceDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NewExpression, default_delete<NewExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NewExpression, default_delete<NewExpression>>) {
        unique_ptr::<NewExpression, default_delete<NewExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ParseResultHolderBase, default_delete<ParseResultHolderBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParseResultHolderBase, default_delete<ParseResultHolderBase>>) {
        unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>) {
        unique_ptr::<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ReturnStatement, default_delete<ReturnStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReturnStatement, default_delete<ReturnStatement>>) {
        unique_ptr::<ReturnStatement, default_delete<ReturnStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Rule, default_delete<Rule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Rule, default_delete<Rule>>) {
        unique_ptr::<Rule, default_delete<Rule>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RuntimeFunction, default_delete<RuntimeFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RuntimeFunction, default_delete<RuntimeFunction>>) {
        unique_ptr::<RuntimeFunction, default_delete<RuntimeFunction>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>>) {
        unique_ptr::<SpecializationDeclaration, default_delete<SpecializationDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<SpreadExpression, default_delete<SpreadExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SpreadExpression, default_delete<SpreadExpression>>) {
        unique_ptr::<SpreadExpression, default_delete<SpreadExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StatementExpression, default_delete<StatementExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StatementExpression, default_delete<StatementExpression>>) {
        unique_ptr::<StatementExpression, default_delete<StatementExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>>) {
        unique_ptr::<StringLiteralExpression, default_delete<StringLiteralExpression>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<StructDeclaration, default_delete<StructDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructDeclaration, default_delete<StructDeclaration>>) {
        unique_ptr::<StructDeclaration, default_delete<StructDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StructExpression, default_delete<StructExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructExpression, default_delete<StructExpression>>) {
        unique_ptr::<StructExpression, default_delete<StructExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StructType, default_delete<StructType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructType, default_delete<StructType>>) {
        unique_ptr::<StructType, default_delete<StructType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Symbol, default_delete<Symbol>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Symbol, default_delete<Symbol>>) {
        unique_ptr::<Symbol, default_delete<Symbol>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TailCallStatement, default_delete<TailCallStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TailCallStatement, default_delete<TailCallStatement>>) {
        unique_ptr::<TailCallStatement, default_delete<TailCallStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TopType, default_delete<TopType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TopType, default_delete<TopType>>) {
        unique_ptr::<TopType, default_delete<TopType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>>) {
        unique_ptr::<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TorqueMacro, default_delete<TorqueMacro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TorqueMacro, default_delete<TorqueMacro>>) {
        unique_ptr::<TorqueMacro, default_delete<TorqueMacro>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>>) {
        unique_ptr::<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TryHandler, default_delete<TryHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TryHandler, default_delete<TryHandler>>) {
        unique_ptr::<TryHandler, default_delete<TryHandler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>>) {
        unique_ptr::<TryLabelExpression, default_delete<TryLabelExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<Type, default_delete<Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Type, default_delete<Type>>) {
        unique_ptr::<Type, default_delete<Type>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TypeAlias, default_delete<TypeAlias>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypeAlias, default_delete<TypeAlias>>) {
        unique_ptr::<TypeAlias, default_delete<TypeAlias>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>) {
        unique_ptr::<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TypeOracle, default_delete<TypeOracle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypeOracle, default_delete<TypeOracle>>) {
        unique_ptr::<TypeOracle, default_delete<TypeOracle>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>>) {
        unique_ptr::<UnionTypeExpression, default_delete<UnionTypeExpression>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>>) {
        unique_ptr::<VarDeclarationStatement, default_delete<VarDeclarationStatement>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<WhileStatement, default_delete<WhileStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WhileStatement, default_delete<WhileStatement>>) {
        unique_ptr::<WhileStatement, default_delete<WhileStatement>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayClassTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayClassTypeHashNode) { UniquePtrArrayClassTypeHashNode::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayMacro) { UniquePtrArrayMacro::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayClassTypeHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayClassTypeHashValueType) {
        UniquePtrArrayClassTypeHashValueType::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayDeclarable) { UniquePtrArrayDeclarable::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayExpression) { UniquePtrArrayExpression::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayField) { UniquePtrArrayField::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayField_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayField_2) { UniquePtrArrayField_2::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayValue) { UniquePtrArrayValue::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_2) {
        UniquePtrArrayStringHashValueType_2::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_6) {
        UniquePtrArrayStringHashValueType_6::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_7) {
        UniquePtrArrayStringHashValueType_7::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_8) {
        UniquePtrArrayStringHashValueType_8::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_11) {
        UniquePtrArrayStringHashValueType_11::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_13) {
        UniquePtrArrayStringHashValueType_13::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayTypeVector) { UniquePtrArrayTypeVector::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayTypeVector_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayTypeVector_2) { UniquePtrArrayTypeVector_2::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayUsizeHashValueType_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayUsizeHashValueType_7) {
        UniquePtrArrayUsizeHashValueType_7::destroy(&*this)
    }
}

impl rt::Destroy for UniquePtrArrayCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayCallable) { UniquePtrArrayCallable::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayStringHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashNode) { UniquePtrArrayStringHashNode::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayBlockHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayBlockHashNode) { UniquePtrArrayBlockHashNode::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayBuiltinPointerType) { UniquePtrArrayBuiltinPointerType::destroy(&*this) }
}

impl rt::Destroy for UniquePtrArrayUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayUnionType) { UniquePtrArrayUnionType::destroy(&*this) }
}

#[inline]
pub unsafe fn make_unique_json_object(__args: Ptr<JsonObject>) -> unique_ptr<JsonObject, default_delete<JsonObject>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<JsonObject>()).cast::<JsonObject>();

        p.construct_move(__args);
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_optional(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: AbstractTypeFlags,
    __args_4: optional_2<Ptr<TypeExpression>>,
    __args_5: Ptr<OptionalStringBasicString>,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()).cast::<AbstractTypeDeclaration>();

        p.construct(*__args, __args_2, __args_3, __args_4, {
            t.p().construct_move_optional_move(__args_5);
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_basic_string_abstract_type_flags(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: AbstractTypeFlags,
    __args_4: Ptr<TypeExpression>,
    __args_5: Ptr<string>,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()).cast::<AbstractTypeDeclaration>();

        p.construct(*__args, __args_2, __args_3, optional_2::from_value(__args_4), {
            *t.p().m() = OptionalStringBasicString::from_value(__args_5);
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_nullopt_t_optional(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: AbstractTypeFlag,
    __args_4: optional_2<Ptr<TypeExpression>>,
    __args_5: nullopt_t,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()).cast::<AbstractTypeDeclaration>();

        p.construct(*__args, __args_2, AbstractTypeFlags::from_flag_abstract_type_flag(__args_3), __args_4, {
            *t.p().m() = OptionalStringBasicString::from_nullopt_t(__args_5);
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_basic_string_abstract_type_flag(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: AbstractTypeFlag,
    __args_4: optional_2<Ptr<TypeExpression>>,
    __args_5: Ptr<string>,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()).cast::<AbstractTypeDeclaration>();

        p.construct(*__args, __args_2, AbstractTypeFlags::from_flag_abstract_type_flag(__args_3), __args_4, {
            *t.p().m() = OptionalStringBasicString::from_value(__args_5);
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_nullopt_t(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: AbstractTypeFlag,
    __args_4: Ptr<TypeExpression>,
    __args_5: nullopt_t,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()).cast::<AbstractTypeDeclaration>();

        p.construct(
            *__args,
            __args_2,
            AbstractTypeFlags::from_flag_abstract_type_flag(__args_3),
            optional_2::from_value(__args_4),
            {
                *t.p().m() = OptionalStringBasicString::from_nullopt_t(__args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_basic_string_abstract_type_flag_2(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: AbstractTypeFlag,
    __args_4: Ptr<TypeExpression>,
    __args_5: Ptr<string>,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()).cast::<AbstractTypeDeclaration>();

        p.construct(
            *__args,
            __args_2,
            AbstractTypeFlags::from_flag_abstract_type_flag(__args_3),
            optional_2::from_value(__args_4),
            {
                *t.p().m() = OptionalStringBasicString::from_value(__args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_assignment_expression_string(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Expression>,
    __args_3: Ptr<OptionalStringBasicString>,
    __args_4: Ptr<Ptr<Expression>>,
) -> unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AssignmentExpression>()).cast::<AssignmentExpression>();

        p.construct_with_op(
            *__args,
            __args_2,
            {
                t.p().construct_move_optional_move(__args_3);
                t.live()
            },
            *__args_4,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_assignment_expression_identifier_expression(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Expression>,
    __args_3: Ptr<IdentifierExpression>,
) -> unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<AssignmentExpression>()).cast::<AssignmentExpression>();

        p.construct(*__args, __args_2, __args_3.cast());
        p
    })
}

#[inline]
pub unsafe fn make_unique_bit_field_struct_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: Ptr<TypeExpression>,
    __args_4: Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
    __args_5: Ptr<OptionalStringBasicString>,
) -> unique_ptr<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>> {
    rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
    rt::temp!(t_2, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<BitFieldStructDeclaration>()).cast::<BitFieldStructDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            {
                *t.p().m() = vector::new_move(__args_4);
                t.live()
            },
            {
                t_2.p().construct_move_optional_move(__args_5);
                t_2.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_block_statement(
    __args: Ptr<SourcePosition>,
) -> unique_ptr<BlockStatement, default_delete<BlockStatement>> {
    rt::temp!(t, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
    rt::temp!(t_2, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<BlockStatement>()).cast::<BlockStatement>(),
        BlockStatement::new(*__args, false, {
            *t_2.p().m() = vector::new();
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_class_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: ClassFlags,
    __args_4: Ptr<TypeExpression>,
    __args_5: Ptr<OptionalStringBasicString>,
    __args_6: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
    __args_7: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    __args_8: Ptr<InstanceTypeConstraints>,
) -> unique_ptr<ClassDeclaration, default_delete<ClassDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>);
    rt::temp!(t_3, vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<ClassDeclaration>()).cast::<ClassDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                t.p().construct_move_optional_move(__args_5);
                t.live()
            },
            {
                *t_2.p().m() = vector::new_move(__args_6);
                t_2.live()
            },
            {
                *t_3.p().m() = vector::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_const_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: Ptr<TypeExpression>,
    __args_4: Ptr<IntrinsicCallExpression>,
) -> unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<ConstDeclaration>()).cast::<ConstDeclaration>(),
        ConstDeclaration::new(*__args, __args_2, __args_3, __args_4.cast()),
    ))
}

#[inline]
pub unsafe fn make_unique_extern_const_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: Ptr<BasicTypeExpression>,
    __args_4: Ptr<string>,
) -> unique_ptr<ExternConstDeclaration, default_delete<ExternConstDeclaration>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<ExternConstDeclaration>()).cast::<ExternConstDeclaration>(),
        ExternConstDeclaration::new(*__args, __args_2, __args_3.cast(), {
            *t_2.p().m() = string::new_move(__args_4);
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_external_builtin_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: bool,
    __args_4: Ptr<Identifier>,
    __args_5: Ptr<ParameterList>,
    __args_6: Ptr<Ptr<TypeExpression>>,
) -> unique_ptr<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>> {
    rt::temp!(t, ParameterList);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<ExternalBuiltinDeclaration>()).cast::<ExternalBuiltinDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                *t.p().m() = ParameterList::new_move(__args_5);
                t.live()
            },
            *__args_6,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_external_macro_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<string>,
    __args_4: Ptr<Ptr<Identifier>>,
    __args_5: Ptr<OptionalStringBasicString>,
    __args_6: Ptr<ParameterList>,
    __args_7: Ptr<Ptr<TypeExpression>>,
    __args_8: Ptr<LabelAndTypesVector>,
) -> unique_ptr<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>> {
    rt::temp!(t, string);
    rt::temp!(t_2, OptionalStringBasicString);
    rt::temp!(t_3, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<ExternalMacroDeclaration>()).cast::<ExternalMacroDeclaration>();

        p.construct(
            *__args,
            __args_2,
            {
                *t.p().m() = string::new_move(__args_3);
                t.live()
            },
            *__args_4,
            {
                t_2.p().construct_move_optional_move(__args_5);
                t_2.live()
            },
            {
                *t_3.p().m() = ParameterList::new_move(__args_6);
                t_3.live()
            },
            *__args_7,
            {
                *t_4.p().m() = LabelAndTypesVector::new_move(__args_8);
                t_4.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_external_runtime_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<ParameterList>,
    __args_5: Ptr<Ptr<TypeExpression>>,
) -> unique_ptr<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>> {
    rt::temp!(t, ParameterList);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<ExternalRuntimeDeclaration>()).cast::<ExternalRuntimeDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            {
                *t.p().m() = ParameterList::new_move(__args_4);
                t.live()
            },
            *__args_5,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_for_loop_statement(
    __args: Ptr<SourcePosition>,
    __args_2: optional_2<Ptr<Statement>>,
    __args_3: optional_2<Ptr<Expression>>,
    __args_4: optional_2<Ptr<Statement>>,
    __args_5: Ptr<Statement>,
) -> unique_ptr<ForLoopStatement, default_delete<ForLoopStatement>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<ForLoopStatement>()).cast::<ForLoopStatement>();

        p.construct(*__args, __args_2, __args_3, __args_4, __args_5);
        p
    })
}

#[inline]
pub unsafe fn make_unique_global_context(
    __args: Ptr<GlobalContext>,
) -> unique_ptr<GlobalContext, default_delete<GlobalContext>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<GlobalContext>()).cast::<GlobalContext>();

        p.construct_move(__args);
        p
    })
}

#[inline]
pub unsafe fn make_unique_identifier(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<i8>,
) -> unique_ptr<Identifier, default_delete<Identifier>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<Identifier>()).cast::<Identifier>(),
        Identifier::new(*__args, {
            *t_2.p().m() = string::with_value(__args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_identifier_expression_string(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<vector<string, allocator<string>>>,
    __args_3: Ptr<Ptr<Identifier>>,
) -> unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>> {
    rt::temp!(t, vector<string, allocator<string>>);
    rt::temp!(t_2, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    rt::temp!(t_3, vector<string, allocator<string>>);
    rt::temp!(t_4, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()).cast::<IdentifierExpression>(),
        IdentifierExpression::with_namespace_qualification(
            *__args,
            {
                *t_3.p().m() = vector::new_move(__args_2);
                t_3.live()
            },
            *__args_3,
            {
                *t_4.p().m() = vector::new();
                t_4.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_identifier_expression_identifier(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
) -> unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>> {
    rt::temp!(t, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    rt::temp!(t_2, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()).cast::<IdentifierExpression>(),
        IdentifierExpression::new(*__args, __args_2, {
            *t_2.p().m() = vector::new();
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_intrinsic_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Identifier>,
    __args_3: Ptr<ParameterList>,
    __args_4: Ptr<Ptr<TypeExpression>>,
) -> unique_ptr<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>> {
    rt::temp!(t, ParameterList);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<IntrinsicDeclaration>()).cast::<IntrinsicDeclaration>();

        p.construct(
            *__args,
            __args_2,
            {
                *t.p().m() = ParameterList::new_move(__args_3);
                t.live()
            },
            *__args_4,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_namespace_str(__args: Ptr<i8>) -> unique_ptr<Namespace, default_delete<Namespace>> {
    rt::temp!(t, string);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<Namespace>()).cast::<Namespace>();

        p.construct({
            *t.p().m() = string::with_value(__args, rt::zeroed!(allocator<i8>));
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_namespace_string(__args: Ptr<string>) -> unique_ptr<Namespace, default_delete<Namespace>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<Namespace>()).cast::<Namespace>();

        p.construct(__args);
        p
    })
}

#[inline]
pub unsafe fn make_unique_new_expression(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<TypeExpression>,
    __args_3: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>,
    __args_4: Ptr<bool>,
) -> unique_ptr<NewExpression, default_delete<NewExpression>> {
    rt::temp!(t, vector<NameAndExpression, allocator<NameAndExpression>>);
    rt::temp!(t_2, vector<NameAndExpression, allocator<NameAndExpression>>);
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<NewExpression>()).cast::<NewExpression>(),
        NewExpression::new(
            *__args,
            __args_2,
            {
                *t_2.p().m() = vector::new_move(__args_3);
                t_2.live()
            },
            *__args_4,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_return_statement_expression(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<Expression>,
) -> unique_ptr<ReturnStatement, default_delete<ReturnStatement>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()).cast::<ReturnStatement>(),
        ReturnStatement::new(*__args, optional_2::from_value(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_return_statement_intrinsic_call_expression(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<IntrinsicCallExpression>,
) -> unique_ptr<ReturnStatement, default_delete<ReturnStatement>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()).cast::<ReturnStatement>(),
        ReturnStatement::new(*__args, optional_2::from_value_ptr(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_specialization_declaration_return_statement(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    __args_5: Ptr<ParameterList>,
    __args_6: Ptr<Ptr<TypeExpression>>,
    __args_7: Ptr<LabelAndTypesVector>,
    __args_8: Ptr<Ptr<ReturnStatement>>,
) -> unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>> {
    rt::temp!(t, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<SpecializationDeclaration>()).cast::<SpecializationDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            {
                *t.p().m() = vector::new_move(__args_4);
                t.live()
            },
            {
                *t_2.p().m() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p().m() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            (*__args_8).cast(),
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_specialization_declaration_statement(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    __args_5: Ptr<ParameterList>,
    __args_6: Ptr<Ptr<TypeExpression>>,
    __args_7: Ptr<LabelAndTypesVector>,
    __args_8: Ptr<Ptr<Statement>>,
) -> unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>> {
    rt::temp!(t, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<SpecializationDeclaration>()).cast::<SpecializationDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            {
                *t.p().m() = vector::new_move(__args_4);
                t.live()
            },
            {
                *t_2.p().m() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p().m() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_symbol(__args: initializer_list<Rule>) -> unique_ptr<Symbol, default_delete<Symbol>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<Symbol>()).cast::<Symbol>();

        p.construct(__args);
        p
    })
}

#[inline]
pub unsafe fn make_unique_torque_builtin_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: bool,
    __args_4: Ptr<Identifier>,
    __args_5: Ptr<ParameterList>,
    __args_6: Ptr<Ptr<TypeExpression>>,
    __args_7: Ptr<bool>,
    __args_8: Ptr<bool>,
    __args_9: Ptr<OptionalStringBasicString>,
    __args_10: Ptr<optional_2<Ptr<Statement>>>,
) -> unique_ptr<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>> {
    rt::temp!(t, ParameterList);
    rt::temp!(t_2, OptionalStringBasicString);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<TorqueBuiltinDeclaration>()).cast::<TorqueBuiltinDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                *t.p().m() = ParameterList::new_move(__args_5);
                t.live()
            },
            *__args_6,
            *__args_7,
            *__args_8,
            {
                t_2.p().construct_move_optional_move(__args_9);
                t_2.live()
            },
            *__args_10,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_torque_macro_declaration_optional(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<OptionalStringBasicString>,
    __args_5: Ptr<ParameterList>,
    __args_6: Ptr<Ptr<TypeExpression>>,
    __args_7: Ptr<LabelAndTypesVector>,
    __args_8: Ptr<bool>,
    __args_9: Ptr<bool>,
    __args_10: Ptr<optional_2<Ptr<Statement>>>,
) -> unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<TorqueMacroDeclaration>()).cast::<TorqueMacroDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            {
                t.p().construct_move_optional_move(__args_4);
                t.live()
            },
            {
                *t_2.p().m() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p().m() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
            *__args_9,
            *__args_10,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_torque_macro_declaration(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<OptionalStringBasicString>,
    __args_5: Ptr<ParameterList>,
    __args_6: Ptr<Ptr<TypeExpression>>,
    __args_7: Ptr<LabelAndTypesVector>,
    __args_8: Ptr<bool>,
    __args_9: Ptr<bool>,
    __args_10: Ptr<Ptr<Statement>>,
) -> unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<TorqueMacroDeclaration>()).cast::<TorqueMacroDeclaration>();

        p.construct(
            *__args,
            __args_2,
            __args_3,
            {
                t.p().construct_move_optional_move(__args_4);
                t.live()
            },
            {
                *t_2.p().m() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p().m() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
            *__args_9,
            optional_2::from_value(*__args_10),
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_try_handler_block_statement(
    __args: Ptr<SourcePosition>,
    __args_2: HandlerKind,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<ParameterList>,
    __args_5: Ptr<BlockStatement>,
) -> unique_ptr<TryHandler, default_delete<TryHandler>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<TryHandler>()).cast::<TryHandler>();

        p.construct(*__args, __args_2, __args_3, __args_4, __args_5.cast());
        p
    })
}

#[inline]
pub unsafe fn make_unique_try_handler_statement(
    __args: Ptr<SourcePosition>,
    __args_2: HandlerKind,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<ParameterList>,
    __args_5: Ptr<Statement>,
) -> unique_ptr<TryHandler, default_delete<TryHandler>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<TryHandler>()).cast::<TryHandler>();

        p.construct(*__args, __args_2, __args_3, __args_4, __args_5);
        p
    })
}

#[inline]
pub unsafe fn make_unique_try_label_expression(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<StatementExpression>,
    __args_3: Ptr<TryHandler>,
) -> unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<TryLabelExpression>()).cast::<TryLabelExpression>(),
        TryLabelExpression::new(*__args, __args_2.cast(), __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_type_oracle(__args: Ptr<TypeOracle>) -> unique_ptr<TypeOracle, default_delete<TypeOracle>> {
    unique_ptr::with_ptr({
        let p = rt::operator_new(size_of::<TypeOracle>()).cast::<TypeOracle>();

        p.construct_move(__args);
        p
    })
}

#[inline]
pub unsafe fn make_unique_union_type_expression(
    __args: Ptr<SourcePosition>,
    __args_2: Ptr<BasicTypeExpression>,
    __args_3: Ptr<BasicTypeExpression>,
) -> unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<UnionTypeExpression>()).cast::<UnionTypeExpression>(),
        UnionTypeExpression::new(*__args, __args_2.cast(), __args_3.cast()),
    ))
}

#[inline]
pub unsafe fn make_unique_var_declaration_statement_nullopt_t(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: nullopt_t,
    __args_5: Ptr<Expression>,
) -> unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()).cast::<VarDeclarationStatement>(),
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            optional_2::from_nullopt_t(__args_4),
            optional_2::from_value(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_var_declaration_statement_type_expression_optional(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: optional_2<Ptr<TypeExpression>>,
    __args_5: Ptr<Expression>,
) -> unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()).cast::<VarDeclarationStatement>(),
        VarDeclarationStatement::new(*__args, __args_2, __args_3, __args_4, optional_2::from_value(__args_5)),
    ))
}

#[inline]
pub unsafe fn make_unique_var_declaration_statement_type_expression(
    __args: Ptr<SourcePosition>,
    __args_2: bool,
    __args_3: Ptr<Identifier>,
    __args_4: Ptr<TypeExpression>,
    __args_5: Ptr<Expression>,
) -> unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()).cast::<VarDeclarationStatement>(),
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            optional_2::from_value(__args_4),
            optional_2::from_value(__args_5),
        ),
    ))
}

impl __temporary_buffer_deleter<Ptr<ExternMacro>> {
    #[inline]
    pub unsafe fn call_extern_macro(&self, __ptr: Ptr<Ptr<ExternMacro>>) {
        __libcpp_deallocate_unsized(__ptr, align_of::<Ptr<ExternMacro>>());
    }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer(
    mut __count: isize,
) -> unique_ptr_2<Ptr<ExternMacro>, __temporary_buffer_deleter<Ptr<ExternMacro>>> {
    let mut ptr: Ptr<Ptr<ExternMacro>> = Ptr::null();
    let max_count = ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<Ptr<ExternMacro>>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __is_overaligned_for_new(align_of::<Ptr<ExternMacro>>()) {
            let al: align_val_t = align_of::<Ptr<ExternMacro>>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<Ptr<ExternMacro>>()), al)
                .cast();
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<Ptr<ExternMacro>>())).cast();
        }
        if !ptr.is_null() {
            break;
        }
        __count /= 2;
    }
    <unique_ptr_2<Ptr<ExternMacro>, __temporary_buffer_deleter<Ptr<ExternMacro>>>>::with_ptr_move(
        ptr,
        __temporary_buffer_deleter::<Ptr<ExternMacro>>::with_count(__count),
    )
}
