// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/implementation-visitor.cc, src/torque/implementation-visitor.h

use std::marker::PhantomData;
use crate::imports::{base64_length_from_binary, binary_to_base64};
use crate::include::v8_maybe::New;
use crate::lib::map;
use crate::lib::algorithm::{any_of_2, find_wrap_iter, min_element};
use crate::lib::ctype::isspace;
use crate::lib::functional::{
    NewCopyGenerateExportedMacrosAssemblerClosure, __policy_storage, equal_to, function, function_7,
};
use crate::lib::hash_table::{HashNodeIdentifier, __hash_const_iterator, __hash_node, __hash_node_destructor};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t5, setprecision};
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::iterator::{__wrap_iter, back_inserter, eq_wrap_iter};
use crate::lib::map::{
    MapConstIteratorLocalValue, MapConstIteratorVisitResult, MapIteratorStringConst, MapLocalValue,
    MapStringBasicStringString, MapVisitResult, eq_tree_const_iterator, ne,
};
use crate::lib::memory::{
    Destroy_5, UniquePtrLocalValue, allocator, default_delete, eq_value_ptrrtcvoid,
    make_unique_with_args_bindings_manager, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::optional::{
    NULLOPT, OptionalBitField, OptionalCfgAssembler, OptionalIncludeGuardScope, OptionalLocationReference,
    OptionalMoveBaseFnFunction_19, OptionalMoveBaseLocalLabel, OptionalMoveBaseStringStack, OptionalMoveBaseTypePtr,
    OptionalStorageBaseGenericType, OptionalStringBasicString, OptionalUsizeTuple, OptionalVisitResult,
    __optional_destruct_base, __optional_storage_base, optional, optional_2, optional_3, swap,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::{SetCppInclude, SetSourceId, SetStringString};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    HashBasicString, add, add_str, add_str_copy, add_string, add_string_copy, add_string_string,
    add_string_string_copy, eq, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::simdutf::simdutf::BASE64_DEFAULT;
use crate::lib::tree::{__tree_const_iterator, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::tie_with_2_args;
use crate::lib::unordered_map::{UnorderedMapIdentifier, __hash_map_const_iterator, eq_hash_const_iterator, unordered_map};
use crate::lib::unordered_set::UnorderedSetMacro;
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::vector::{
    LabelDeclarationVector, NameVector, TypeVector, VectorAggregateType, VectorBitFieldStructType, VectorDeclarable,
    VectorGenericCallable, VectorLocalLabel, VectorTorqueMacro, VectorTypePtr, vector,
};
use crate::opaque::__hash_value_type;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{FieldSections, Flags, bitand_4};
use crate::src::base::logging::{UNREACHABLE_CODE_MESSAGE, check, check_ne, unreachable, v8_fatal};
use crate::src::torque::utils;
use crate::src::torque::ast::{
    AssertKind, AssertStatement, AssignmentExpression, AssumeTypeImpossibleExpression, AstNodeKind, BlockStatement,
    BreakStatement, CallExpression, CallMethodExpression, ConditionalExpression, ContinueStatement, DebugStatement,
    DebugStatementKind, DereferenceExpression, ElementAccessExpression, EnumDescription, Expression,
    ExpressionStatement, FieldAccessExpression, FloatingPointLiteralExpression, ForLoopStatement, GotoStatement,
    Identifier, IdentifierExpression, IfStatement, IncrementDecrementExpression, IncrementDecrementOperator,
    IntegerLiteralExpression, IntrinsicCallExpression, LocationExpression, LogicalAndExpression, LogicalOrExpression,
    NameAndExpression, NewExpression, ReturnStatement, SpreadExpression, Statement, StatementExpression,
    StringLiteralExpression, StructExpression, THIS_PARAMETER_NAME, TailCallStatement, TryLabelExpression,
    TypeswitchStatement, VarDeclarationStatement, WhileStatement, is_deferred, make_node_identifier_str,
};
use crate::src::torque::cc_generator::CCGenerator;
use crate::src::torque::cfg::{Block, CfgAssembler, CfgAssemblerScopedTemporaryBlock};
use crate::src::torque::constants::{FieldSynchronization, STATIC_ASSERT_MACRO_STRING, TORQUE_INTERNAL_NAMESPACE_STRING};
use crate::src::torque::copies::lib::algorithm::{replace_if, unique_copy};
use crate::src::torque::copies::lib::memory::make_shared;
use crate::src::torque::copies::lib::tuple::{TupleUsizeString, get_mut_1};
use crate::src::torque::copies::src::base::logging::{cmp_eq_impl_type_vector, cmp_eq_impl_visit_result};
use crate::src::torque::cpp_builder::{Class, File, Function, IncludeGuardScope, TemplateParameter};
use crate::src::torque::csa_generator::CSAGenerator;
use crate::src::torque::declarable::{
    Builtin, BuiltinKind, Callable, CurrentScope, Declarable, DeclarableKind, ExternConstant, ExternMacro,
    GenericCallable, Intrinsic, Macro, Method, Namespace, NamespaceConstant, OutputType, QualifiedName,
    RuntimeFunction, Scope, TorqueMacro, TypeAlias, Value, print_callable, print_qualified_name,
};
use crate::src::torque::declaration_visitor::DeclarationVisitor;
use crate::src::torque::declarations::{
    BREAK_LABEL_NAME, CATCH_LABEL_NAME, CONTINUE_LABEL_NAME, Declarations, FROM_CONSTEXPR_MACRO_NAME,
    MACRO_END_LABEL_NAME,
};
use crate::src::torque::global_context::{
    CppInclude, GlobalContext, KytheInlineMetadata, PerFileStreams, TargetArchitecture,
};
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, GotoExternalInstruction, Instruction, LoadBitFieldInstruction,
    LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction, PushBuiltinPointerInstruction,
    PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction, StoreReferenceInstruction,
    UnsafeCastInstruction,
};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::parameter_difference::ParameterDifference;
use crate::src::torque::rust_generator::{RustBorder, RustGenerator};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, LineAndColumn, SourceFileMap, SourceId, SourcePosition,
    position_as_string, print_source_position,
};
use crate::src::torque::type_inference::TypeArgumentInference;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::types::{
    AggregateType, BitField, BitFieldStructType, BuiltinPointerType, ClassType, ClassificationFlag, Field,
    LabelDeclaration, ParameterTypes, Signature, SpecializationKey, StructType, TopType, Type, VisitResult,
    VisitResultVector, is_assignable_from, lower_parameter_types, lower_type, lowered_slot_count, print_signature,
    print_type, print_type_vector, project_struct_field, size_of_, subtract_type,
};
use crate::src::torque::utils::{
    BottomOffset, ListPrintAdaptor, MessageBuilder, NamespaceScope, NullOStream, PrintListClosure, Stack, StackRange,
    TorqueAbortCompilation, camelify_string, capify_string_with_underscores, error, error_i8, error_i8_2, error_i8_3,
    error_i8_i8, error_with_2_args, error_with_4_args, error_with_arg, lint_2, lint_3, lint_string_basic_string,
    print_comma_separated_list_string, print_comma_separated_list_with_transform_type_vector, print_list,
    replace_file_contents_if_different, report_error, report_error_3, report_error_4, report_error_i8,
    report_error_i8_3, report_error_type, report_error_type_type, report_error_type_vector, report_error_with_2_args,
    report_error_with_6_args, report_error_with_arg, starts_with_single_underscore, string_ends_with,
    string_literal_quote, string_literal_unquote, string_starts_with, to_string_source_position, underlinify_path,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// LocationReference is the representation of an l-value, so a value that might
/// allow for assignment. For uniformity, this class can also represent
/// unassignable temporaries. Assignable values fall in two categories:
///   - stack ranges that represent mutable variables, including structs.
///   - field or element access expressions that generate operator calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationReference {
    pub variable: OptionalVisitResult,
    pub temporary: OptionalVisitResult,
    pub temporary_description: OptionalStringBasicString,
    pub heap_reference: OptionalVisitResult,
    pub heap_reference_synchronization: FieldSynchronization,
    pub heap_slice: OptionalVisitResult,
    pub eval_function: OptionalStringBasicString,
    pub assign_function: OptionalStringBasicString,
    pub call_arguments: VisitResultVector,
    pub binding: optional_2<Ptr<Binding<LocalValue>>>,
    /// The location of the bitfield struct that contains this bitfield, if this
    /// reference is a bitfield access. Uses a shared_ptr so that LocationReference
    /// is copyable, allowing us to set this field equal to a copy of a
    /// stack-allocated LocationReference.
    pub bit_field_struct: shared_ptr<LocationReference>,
    pub bit_field: OptionalBitField,
}

impl LocationReference {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.variable.construct_move_optional_move_2(other.variable.p());
        self.temporary.construct_move_optional_move_2(other.temporary.p());
        self.temporary_description.construct_move_optional_move(other.temporary_description.p());
        self.heap_reference.construct_move_optional_move_2(other.heap_reference.p());
        self.m().heap_reference_synchronization = other.heap_reference_synchronization;
        self.heap_slice.construct_move_optional_move_2(other.heap_slice.p());
        self.eval_function.construct_move_optional_move(other.eval_function.p());
        self.assign_function.construct_move_optional_move(other.assign_function.p());
        self.m().call_arguments = VisitResultVector::new_move(other.call_arguments.p());
        self.m().binding = other.binding;
        self.m().bit_field_struct = shared_ptr::new_move(other.bit_field_struct.p());
        self.bit_field.construct_move_optional_move_2(other.bit_field.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.variable.construct_copy(other.variable.p());

        self.temporary.construct_copy(other.temporary.p());

        self.temporary_description.construct_copy(other.temporary_description.p());

        self.heap_reference.construct_copy(other.heap_reference.p());

        self.m().heap_reference_synchronization = other.heap_reference_synchronization;
        self.heap_slice.construct_copy(other.heap_slice.p());

        self.eval_function.construct_copy(other.eval_function.p());

        self.assign_function.construct_copy(other.assign_function.p());

        self.m().call_arguments = VisitResultVector::new_copy(other.call_arguments.p());

        self.m().binding = other.binding;
        self.m().bit_field_struct = shared_ptr::new_copy(other.bit_field_struct);

        self.bit_field.construct_copy(other.bit_field.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.variable.assign_move_optional_move(other.variable.p());
        self.temporary.assign_move_optional_move(other.temporary.p());
        self.temporary_description.assign_move(other.temporary_description.p());
        self.heap_reference.assign_move_optional_move(other.heap_reference.p());
        self.m().heap_reference_synchronization = other.heap_reference_synchronization;
        self.heap_slice.assign_move_optional_move(other.heap_slice.p());
        self.eval_function.assign_move(other.eval_function.p());
        self.assign_function.assign_move(other.assign_function.p());
        self.call_arguments.assign_move(other.call_arguments.p());
        self.m().binding = other.binding;
        self.bit_field_struct.assign_move(other.bit_field_struct.p());
        self.bit_field.assign_move_optional_move(other.bit_field.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.bit_field.destroy();
        self.bit_field_struct.destroy();
        self.call_arguments.destroy();
        self.assign_function.destroy();
        self.eval_function.destroy();
        self.heap_slice.destroy();
        self.heap_reference.destroy();
        self.temporary_description.destroy();
        self.temporary.destroy();
        self.variable.destroy();
    }

    /// An assignable stack range.
    #[inline]
    pub unsafe fn variable_access(
        ret: Ptr<Self>,
        variable: Ptr<VisitResult>,
        binding: optional_2<Ptr<Binding<LocalValue>>>,
    ) {
        rt::dcheck!(variable.is_on_stack());
        ret.construct();
        let _result = rt::guard(ret);
        ret.variable.assign_value_visit_result(variable);
        ret.m().binding = binding;
        core::mem::forget(_result);
    }

    /// An unassignable value. {description} is only used for error messages.
    #[inline]
    pub unsafe fn temporary_with_temporary(ret: Ptr<Self>, temporary: Ptr<VisitResult>, description: Ptr<string>) {
        ret.construct();
        let _result = rt::guard(ret);
        ret.temporary.assign_value_visit_result(temporary);
        ret.temporary_description.assign_value_string_basic_string(description);
        core::mem::forget(_result);
    }

    /// A heap reference, that is, a tagged value and an offset to encode an inner
    /// pointer.
    #[inline]
    pub unsafe fn heap_reference_with_heap_reference(
        ret: Ptr<Self>,
        heap_reference: Ptr<VisitResult>,
        synchronization: FieldSynchronization,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        // DCHECK(TypeOracle::match_reference_generic(heap_reference.type()));
        ret.heap_reference.assign_value_visit_result(heap_reference);
        ret.m().heap_reference_synchronization = synchronization;
        core::mem::forget(_result);
    }

    /// A reference to an array on the heap. That is, a tagged value, an offset to
    /// encode an inner pointer, and the number of elements.
    #[inline]
    pub unsafe fn heap_slice_with_heap_slice(ret: Ptr<Self>, heap_slice: Ptr<VisitResult>) {
        ret.construct();
        let _result = rt::guard(ret);
        // DCHECK(Type::match_unary_generic(heap_slice.type(), TypeOracle::get_const_slice_generic()) ||
        //     Type::match_unary_generic(heap_slice.type(), TypeOracle::get_mutable_slice_generic()));
        ret.heap_slice.assign_value_visit_result(heap_slice);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn array_access(ret: Ptr<Self>, base: Ptr<VisitResult>, offset: Ptr<VisitResult>) {
        ret.construct();
        let _result = rt::guard(ret);
        ret.eval_function.assign_value_string_basic_string(Ptr::to(
            &mut rt::scoped(string::with_value(c"[]".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        ret.assign_function.assign_value_string_basic_string(Ptr::to(
            &mut rt::scoped(string::with_value(c"[]=".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        {
            rt::temp!(t, [VisitResult; 2]);
            rt::temp!(t_2, VisitResultVector);
            ret.call_arguments.assign_move({
                *t_2.p().m() = VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                    ({
                        {
                            let a = t.p().cast::<VisitResult>();
                            a.construct_copy(base);

                            a.add(1).construct_copy(offset);
                        }
                        t.live()
                    })
                    .raw(),
                ));
                t_2.live()
            });
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn field_access(ret: Ptr<Self>, object: Ptr<VisitResult>, fieldname: Ptr<string>) {
        ret.construct();
        let _result = rt::guard(ret);
        {
            rt::temp!(t, string);
            ret.eval_function.assign_value_string_basic_string({
                add_str_copy(t.p(), c".".p(), fieldname);
                t.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            ret.assign_function.assign_value_string_basic_string({
                add_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c".".p(), fieldname);
                        t.live()
                    },
                    c"=".p(),
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t, [VisitResult; 1]);
            rt::temp!(t_2, VisitResultVector);
            ret.call_arguments.assign_move({
                *t_2.p().m() = VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                    ({
                        let a = t.p().cast::<VisitResult>();
                        a.construct_copy(object);
                        t.live()
                    })
                    .raw(),
                ));
                t_2.live()
            });
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn bit_field_access(ret: Ptr<Self>, object: Ptr<Self>, field: Ptr<BitField>) {
        ret.construct();
        let _result = rt::guard(ret);
        ret.bit_field_struct.assign_shared_ptr(Ptr::to(&mut rt::scoped(make_shared(object)).0));
        ret.bit_field.assign_value(field);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn is_const(&self) -> bool {
        if self.is_heap_reference() {
            let mut is_const = false;
            let success: bool =
                rt::ok!(TypeOracle::match_reference_generic(self.heap_reference().type_(), is_const.p())).has_value();
            check!(success, c"success");
            return is_const;
        }
        self.is_temporary()
    }

    #[inline]
    pub unsafe fn is_variable_access(&self) -> bool {
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::has_value(&self.variable.base)
    }

    #[inline]
    // DCHECK(is_variable_access());
    pub unsafe fn variable(&self) -> Ptr<VisitResult> { self.variable.deref_2() }

    #[inline]
    pub unsafe fn is_temporary(&self) -> bool {
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::has_value(&self.temporary.base)
    }

    #[inline]
    // DCHECK(is_temporary());
    pub unsafe fn temporary(&self) -> Ptr<VisitResult> { self.temporary.deref_2() }

    #[inline]
    pub unsafe fn is_heap_reference(&self) -> bool {
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::has_value(
            &self.heap_reference.base,
        )
    }

    #[inline]
    // DCHECK(is_heap_reference());
    pub unsafe fn heap_reference(&self) -> Ptr<VisitResult> { self.heap_reference.deref_2() }

    #[inline]
    // DCHECK(is_heap_reference());
    pub unsafe fn heap_reference_synchronization(&self) -> FieldSynchronization { self.heap_reference_synchronization }

    #[inline]
    pub unsafe fn is_heap_slice(&self) -> bool {
        __optional_storage_base::<VisitResult, __optional_destruct_base<VisitResult>>::has_value(&self.heap_slice.base)
    }

    #[inline]
    // DCHECK(is_heap_slice());
    pub unsafe fn heap_slice(&self) -> Ptr<VisitResult> { self.heap_slice.deref_2() }

    #[inline]
    pub unsafe fn is_bit_field_access(&self) -> bool {
        let is_bitfield_access: bool = !eq_value_ptrrtcvoid(self.bit_field_struct, Ptr::null());
        // DCHECK_EQ(is_bitfield_access, bit_field.has_value());
        is_bitfield_access
    }

    #[inline]
    // DCHECK(is_bit_field_access());
    pub unsafe fn bit_field_struct_location(&self) -> Ptr<Self> { self.bit_field_struct.deref() }

    #[inline]
    // DCHECK(is_bit_field_access());
    pub unsafe fn bit_field(&self) -> Ptr<BitField> { self.bit_field.deref_2() }

    #[inline]
    pub unsafe fn referenced_type(&self) -> optional_2<Ptr<Type>> {
        if self.is_heap_reference() {
            return optional_2::from_value(
                *(*Ptr::to(&mut rt::ok!(TypeOracle::match_reference_generic(
                    self.heap_reference().type_(),
                    Ptr::null()
                ))))
                .deref_move(),
            );
        }
        if self.is_heap_slice() {
            let type_: optional_2<Ptr<Type>> =
                Type::match_unary_generic(self.heap_slice().type_(), rt::ok!(TypeOracle::get_mutable_slice_generic()));
            if type_.to_bool() {
                return optional_2::from_value_2(*type_.deref_mut());
            }
            return Type::match_unary_generic(
                self.heap_slice().type_(),
                rt::ok!(TypeOracle::get_const_slice_generic()),
            );
        }
        if self.is_bit_field_access() {
            return optional_2::from_value_2(self.bit_field.arrow_2().name_and_type.type_);
        }
        if self.is_variable_access() || self.is_heap_slice() || self.is_temporary() {
            return optional_2::from_value(self.get_visit_result().type_());
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_visit_result(&self) -> Ptr<VisitResult> {
        if self.is_variable_access() {
            return self.variable();
        }
        if self.is_heap_slice() {
            return self.heap_slice();
        }
        rt::dcheck!(self.is_temporary());
        self.temporary()
    }

    /// For error reporting.
    #[inline]
    // DCHECK(is_temporary());
    pub unsafe fn temporary_description(&self) -> Ptr<string> { self.temporary_description.deref() }

    #[inline]
    pub unsafe fn is_call_access(&self) -> bool {
        let is_call_access: bool =
            __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.eval_function.base);
        // DCHECK_EQ(is_call_access, assign_function.has_value());
        is_call_access
    }

    #[inline]
    // DCHECK(is_call_access());
    pub unsafe fn call_arguments(&self) -> Ptr<VisitResultVector> { self.call_arguments.p() }

    #[inline]
    // DCHECK(is_call_access());
    pub unsafe fn eval_function(&self) -> Ptr<string> { self.eval_function.deref() }

    #[inline]
    // DCHECK(is_call_access());
    pub unsafe fn assign_function(&self) -> Ptr<string> { self.assign_function.deref() }

    #[inline]
    // DCHECK(is_variable_access());
    pub unsafe fn binding(&self) -> optional_2<Ptr<Binding<LocalValue>>> { self.binding }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().variable = OptionalVisitResult::new();

        self.m().temporary = OptionalVisitResult::new();

        self.m().temporary_description = OptionalStringBasicString::new();

        self.m().heap_reference = OptionalVisitResult::new();

        self.m().heap_reference_synchronization = FieldSynchronization::None;
        self.m().heap_slice = OptionalVisitResult::new();

        self.m().eval_function = OptionalStringBasicString::new();

        self.m().assign_function = OptionalStringBasicString::new();

        self.m().call_arguments = VisitResultVector::new();

        self.m().binding = optional_2::<Ptr<Binding<LocalValue>>>::new();
        self.m().bit_field_struct = <shared_ptr<Self>>::new();

        self.m().bit_field = OptionalBitField::new();
    }
}

impl rt::Destroy for LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocationReference) { LocationReference::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializerResults {
    pub names: NameVector,
    pub field_value_map: MapVisitResult,
}

impl InitializerResults {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().names = NameVector::new();
        self.field_value_map.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.field_value_map.destroy_2();
        self.names.destroy_3();
    }
}

impl rt::Destroy for InitializerResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitializerResults) { InitializerResults::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutForInitialization {
    pub array_lengths: MapVisitResult,
    pub offsets: MapVisitResult,
    pub size: VisitResult,
}

impl LayoutForInitialization {
    #[inline]
    pub unsafe fn construct(&self) {
        self.array_lengths.construct();
        self.offsets.construct();
        self.m().size = VisitResult::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.size.destroy();
        self.offsets.destroy_2();
        self.array_lengths.destroy_2();
    }
}

impl rt::Destroy for LayoutForInitialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutForInitialization) { LayoutForInitialization::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsManager<T> {
    pub current_bindings: unordered_map<string, optional_2<Ptr<Binding<T>>>, HashBasicString, equal_to<string>>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> BindingsManager<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { current_bindings: unordered_map::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(&self) { self.current_bindings.destroy_3(); }

    #[inline]
    pub unsafe fn try_lookup(&self, name: Ptr<string>) -> optional_2<Ptr<Binding<T>>>
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<string, optional_2<Ptr<Binding<T>>>>,
                pair<string, optional_2<Ptr<Binding<T>>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<string, optional_2<Ptr<Binding<T>>>>,
                        pair<string, optional_2<Ptr<Binding<T>>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        if starts_with_single_underscore(name) {
            {
                rt::temp!(t, MessageBuilder);
                {
                    ({
                        error::<Ptr<string>, 22, _, 29>(
                            t.p(),
                            Ptr::new(rt::literal(b"Trying to reference '\0")),
                            name,
                            Ptr::new(rt::literal(b"' which is marked as unused.\0")),
                        );
                        t.live()
                    })
                    .throw();
                    return rt::nothing();
                }
            }
        }
        let binding = *self.current_bindings.index_copy_4(name);
        if binding.to_bool() {
            (*binding.deref_mut()).set_used();
        }
        binding
    }
}

impl<T: Copy> New for BindingsManager<T> {
    #[inline(always)]
    unsafe fn new() -> Self { BindingsManager::<T>::new() }
}

impl<T: Copy> rt::Destroy for BindingsManager<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingsManager<T>) { BindingsManager::<T>::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding<T> {
    pub base: T,
    pub manager: Ptr<BindingsManager<T>>,
    pub name: string,
    pub previous_binding: optional_2<Ptr<Binding<T>>>,
    pub declaration_position: SourcePosition,
    pub used: bool,
    pub written: bool,
    pub unique_index: usize,
}

rt::derives!([T: Copy] Binding<T>, base: T);

impl Binding<LocalLabel> {
    #[inline]
    pub unsafe fn construct(
        &self,
        manager: Ptr<BindingsManager<LocalLabel>>,
        name: Ptr<string>,
        args: Ptr<LocalLabel>,
    ) {
        *self.p().cast::<LocalLabel>().m() = LocalLabel::new_move(args);

        self.m().manager = manager;
        self.m().name = string::new_copy(name);

        self.m().previous_binding = optional_2::from_value(self.p());
        self.m().declaration_position = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        self.m().used = false;
        self.m().written = false;
        let v = *NEXT_UNIQUE_BINDING_INDEX.p();
        *NEXT_UNIQUE_BINDING_INDEX.p().m() = v.wrapping_add(1);
        self.m().unique_index = v;
        swap(self.previous_binding.p(), self.manager.current_bindings.index_copy_4(name));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.used && !self.skip_lint_check() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    lint_string_basic_string::<57>(
                        t_2.p(),
                        {
                            self.binding_type_string(t.p());
                            t.live()
                        },
                        Ptr::new(rt::literal(b"'\0")),
                        self.name.p(),
                        Ptr::new(rt::literal(b"' is never used. Prefix with '_' if this is intentional.\0")),
                    );
                    t_2.live()
                })
                .position(self.declaration_position);
            }
        }
        if self.check_written() && !self.written && !self.skip_lint_check() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    lint_string_basic_string::<54>(
                        t_2.p(),
                        {
                            self.binding_type_string(t.p());
                            t.live()
                        },
                        Ptr::new(rt::literal(b"'\0")),
                        self.name.p(),
                        Ptr::new(rt::literal(b"' is never assigned to. Use 'const' instead of 'let'.\0")),
                    );
                    t_2.live()
                })
                .position(self.declaration_position);
            }
        }
        self.manager.current_bindings.index_copy_4(self.name.p()).assign_optional(self.previous_binding.p());
        self.name.destroy();
        LocalLabel::destroy(self);
    }

    #[inline]
    pub unsafe fn binding_type_string(&self, ret: Ptr<string>) {
        *ret.m() = string::with_value(c"Label ".p(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn check_written(&self) -> bool { false }
}

impl Binding<LocalValue> {
    #[inline]
    pub unsafe fn construct(
        &self,
        manager: Ptr<BindingsManager<LocalValue>>,
        name: Ptr<string>,
        args: Ptr<LocalValue>,
    ) {
        LocalValue::construct_move(self, args);

        self.m().manager = manager;
        self.m().name = string::new_copy(name);

        self.m().previous_binding = optional_2::from_value(self.p());
        self.m().declaration_position = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        self.m().used = false;
        self.m().written = false;
        let v = *NEXT_UNIQUE_BINDING_INDEX.p();
        *NEXT_UNIQUE_BINDING_INDEX.p().m() = v.wrapping_add(1);
        self.m().unique_index = v;
        swap(self.previous_binding.p(), self.manager.current_bindings.index_copy_4(name));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.used && !self.skip_lint_check() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    lint_string_basic_string::<57>(
                        t_2.p(),
                        {
                            self.binding_type_string(t.p());
                            t.live()
                        },
                        Ptr::new(rt::literal(b"'\0")),
                        self.name.p(),
                        Ptr::new(rt::literal(b"' is never used. Prefix with '_' if this is intentional.\0")),
                    );
                    t_2.live()
                })
                .position(self.declaration_position);
            }
        }
        if rt::ok!(self.check_written(), rt::uncaught()) && !self.written && !self.skip_lint_check() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                ({
                    lint_string_basic_string::<54>(
                        t_2.p(),
                        {
                            self.binding_type_string(t.p());
                            t.live()
                        },
                        Ptr::new(rt::literal(b"'\0")),
                        self.name.p(),
                        Ptr::new(rt::literal(b"' is never assigned to. Use 'const' instead of 'let'.\0")),
                    );
                    t_2.live()
                })
                .position(self.declaration_position);
            }
        }
        self.manager.current_bindings.index_copy_4(self.name.p()).assign_optional(self.previous_binding.p());
        self.name.destroy();
        LocalValue::destroy(self);
    }

    #[inline]
    pub unsafe fn set_written(&self) { self.m().written = true; }

    #[inline]
    pub unsafe fn binding_type_string(&self, ret: Ptr<string>) {
        *ret.m() = string::with_value(c"Variable ".p(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn check_written(&self) -> bool {
        // Do the check only for non-const variables and non struct types.
        let binding = *(*self.manager.current_bindings.index_copy_4(self.name.p())).deref_mut();
        if !binding.is_accessible_non_lazy() {
            return false;
        }
        rt::local!(ref_, LocationReference);
        rt::ok!(binding.get_location_reference(ref_, binding));
        let _ref = rt::guard(ref_);
        if !ref_.is_variable_access() {
            return false;
        }
        !ref_.get_visit_result().type_().struct_supertype().to_bool()
    }
}

impl<T: Copy> Binding<T> {
    #[inline]
    pub unsafe fn construct_identifier(&self, manager: Ptr<BindingsManager<T>>, name: Ptr<Identifier>, args: Ptr<T>)
    where
        Self: Construct<T, string>,
    {
        <Self as Construct<T, string>>::construct(self, manager, name.value.p(), args);
        self.m().declaration_position = name.pos;
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.name.p() }

    #[inline]
    pub unsafe fn declaration_position(&self) -> SourcePosition { self.declaration_position }

    #[inline]
    pub unsafe fn set_used(&self) { self.m().used = true; }

    #[inline]
    pub unsafe fn unique_index(&self) -> usize { self.unique_index }

    #[inline]
    pub unsafe fn skip_lint_check(&self) -> bool { self.name.length() > 0 && *self.name.index(0) as u8 == b'_' }
}

impl rt::Destroy for Binding<LocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binding<LocalLabel>) {
        let _hidden = rt::hide_thrown();
        Binding::<LocalLabel>::destroy(&*this)
    }
}

impl rt::Destroy for Binding<LocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binding<LocalValue>) {
        let _hidden = rt::hide_thrown();
        Binding::<LocalValue>::destroy(&*this)
    }
}

rt::forward!(Binding<LocalLabel> as Construct<LocalLabel, string>: construct(&self, manager: Ptr<BindingsManager<LocalLabel>>, name: Ptr<string>, args: Ptr<LocalLabel>) = Self::construct);
rt::forward!(Binding<LocalValue> as Construct<LocalValue, string>: construct(&self, manager: Ptr<BindingsManager<LocalValue>>, name: Ptr<string>, args: Ptr<LocalValue>) = Self::construct);

pub trait Construct<T, U>: Sized {
    unsafe fn construct(&self, manager: Ptr<BindingsManager<T>>, name: Ptr<U>, args: Ptr<T>);
}

impl<T: Copy> Construct<T, Identifier> for Binding<T>
where
    Self: Construct<T, string>,
{
    #[inline(always)]
    unsafe fn construct(&self, manager: Ptr<BindingsManager<T>>, name: Ptr<Identifier>, args: Ptr<T>) {
        Binding::<T>::construct_identifier(self, manager, name, args)
    }
}

rt::forward!(Binding<LocalLabel> as Destroy_5: destroy(&self) = Self::destroy);
rt::forward!(Binding<LocalValue> as Destroy_5: destroy(&self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBindings<T> {
    pub manager: Ptr<BindingsManager<T>>,
    pub bindings: vector<
        unique_ptr<Binding<T>, default_delete<Binding<T>>>,
        allocator<unique_ptr<Binding<T>, default_delete<Binding<T>>>>,
    >,
}

impl<T: Copy> BlockBindings<T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Binding<T>: Destroy_5,
    {
        self.bindings.destroy_4();
    }

    #[inline]
    pub unsafe fn new(manager: Ptr<BindingsManager<T>>) -> Self { Self { manager, bindings: vector::new() } }

    #[inline]
    pub unsafe fn add_identifier(&self, name: Ptr<Identifier>, value: Ptr<T>, mark_as_used: bool) -> Ptr<Binding<T>>
    where
        __split_buffer<unique_ptr<Binding<T>, default_delete<Binding<T>>>>: rt::Destroy,
        unique_ptr<Binding<T>, default_delete<Binding<T>>>: rt::Destroy,
        Binding<T>: Construct<T, string>,
    {
        rt::ok!(self.report_error_if_already_bound(name.value.p()));
        rt::scoped!(
            unique_ptr<Binding<T>, default_delete<Binding<T>>>,
            binding = make_unique_with_args_bindings_manager::<T, Identifier>(self.manager, name, value)
        );
        let result: Ptr<Binding<T>> = binding.get();
        if mark_as_used {
            binding.arrow().set_used();
        }
        self.bindings.push_back_move_3(binding.p());
        result
    }

    #[inline]
    pub unsafe fn report_error_if_already_bound(&self, name: Ptr<string>) {
        for binding in rt::each(self.bindings.begin_mut().__i, self.bindings.end_mut().__i) {
            if eq(binding.arrow().name(), name) {
                {
                    report_error_3::<SourcePosition, 24, _, 58, SourcePosition>(
                        Ptr::new(rt::literal(b"redeclaration of name \"\0")),
                        name,
                        Ptr::new(rt::literal(b"\" in the same block is illegal, previous declaration at: \0")),
                        Ptr::to(&mut binding.arrow().declaration_position()),
                    );
                    return rt::nothing();
                };
            }
        }
    }
}

impl BlockBindings<LocalValue> {
    #[inline]
    pub unsafe fn add(
        &self,
        name: Ptr<string>,
        value: Ptr<LocalValue>,
        mark_as_used: bool,
    ) -> Ptr<Binding<LocalValue>> {
        rt::ok!(self.report_error_if_already_bound(name));
        rt::scoped!(UniquePtrLocalValue, binding = make_unique_with_args_bindings_manager(self.manager, name, value));
        let result: Ptr<Binding<LocalValue>> = binding.get();
        if mark_as_used {
            binding.arrow().set_used();
        }
        self.bindings.push_back_move_3(binding.p());
        result
    }
}

impl<T: Copy> rt::Destroy for BlockBindings<T>
where
    Binding<T>: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockBindings<T>) {
        let _hidden = rt::hide_thrown();
        BlockBindings::<T>::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalValue {
    pub value: OptionalLocationReference,
    pub lazy: optional<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>,
    pub inaccessible_explanation: string,
}

impl LocalValue {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.value.construct_copy_location_reference(other.value.p());

        self.lazy.construct_copy(other.lazy.p());

        self.m().inaccessible_explanation = string::new_copy(other.inaccessible_explanation.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.value.construct_move_location_reference(other.value.p());
        self.lazy.construct_move_optional_move(other.lazy.p());
        self.m().inaccessible_explanation = string::new_move(other.inaccessible_explanation.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inaccessible_explanation.destroy();
        self.lazy.destroy();
        self.value.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, reference: Ptr<LocationReference>) {
        self.value.construct_from_value(reference);

        self.m().lazy = optional::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::new();

        self.m().inaccessible_explanation = string::new();
    }

    #[inline]
    pub unsafe fn construct_from_string(&self, inaccessible_explanation: Ptr<string>) {
        self.value.construct();

        self.m().lazy = optional::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::new();

        self.m().inaccessible_explanation = string::new_move(inaccessible_explanation);
    }

    #[inline]
    pub unsafe fn construct_from_fn(&self, lazy: Ptr<function<*mut LocationReference>>) {
        self.value.construct();

        self.m().lazy =
            optional::<function<*mut LocationReference>, OptionalMoveBaseFnFunction_19>::from_value_fn(lazy);

        self.m().inaccessible_explanation = string::new();
    }

    #[inline]
    pub unsafe fn get_location_reference(&self, ret: Ptr<LocationReference>, binding: Ptr<Binding<Self>>) {
        if self.value.to_bool_2() {
            let ref_: Ptr<LocationReference> = self.value.deref_mut_2();
            if ref_.is_variable_access() {
                // Attach the binding to enable the never-assigned-to lint check.
                {
                    rt::temp!(t, VisitResult);
                    LocationReference::variable_access(
                        ret,
                        {
                            t.p().construct_copy(ref_.get_visit_result());
                            t.live()
                        },
                        optional_2::from_value_2(binding),
                    );
                }
                return;
            }
            ret.construct_copy(ref_);
        } else if self.lazy.to_bool() {
            rt::ok!(self.lazy.deref_mut().call_fn(ret));
            return;
        } else {
            {
                rt::temp!(t, MessageBuilder);
                {
                    ({
                        error_with_4_args::<Ptr<string>, [i8; 15], string, [i8; 3], _>(
                            t.p(),
                            Ptr::new(rt::literal(b"Cannot access \0")),
                            binding.name(),
                            Ptr::new(rt::literal(b": \0")),
                            self.inaccessible_explanation.p(),
                        );
                        t.live()
                    })
                    .throw();
                    return rt::nothing();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn is_accessible_non_lazy(&self) -> bool {
        __optional_storage_base::<LocationReference, __optional_destruct_base<LocationReference>>::has_value(
            &self.value.base,
        )
    }
}

impl rt::Destroy for LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalValue) { LocalValue::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalLabel {
    pub block: Ptr<Block>,
    pub parameter_types: TypeVector,
}

impl LocalLabel {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { block: other.block, parameter_types: TypeVector::new_move(other.parameter_types.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parameter_types.destroy_3(); }

    #[inline]
    pub unsafe fn new(block: Ptr<Block>, parameter_types: Ptr<TypeVector>) -> Self {
        Self { block, parameter_types: TypeVector::new_move(parameter_types) }
    }
}

impl rt::Destroy for LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalLabel) { LocalLabel::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arguments {
    pub parameters: VisitResultVector,
    pub labels: VectorLocalLabel,
}

impl Arguments {
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters: VisitResultVector::new(), labels: VectorLocalLabel::new() } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            parameters: VisitResultVector::new_copy(other.parameters.p()),
            labels: VectorLocalLabel::new_copy_2(other.labels.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            parameters: VisitResultVector::new_move(other.parameters.p()),
            labels: VectorLocalLabel::new_move(other.labels.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.labels.destroy_3();
        self.parameters.destroy();
    }
}

impl rt::Destroy for Arguments {
    #[inline(always)]
    unsafe fn destroy(this: *mut Arguments) { Arguments::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor {
    pub assembler: OptionalCfgAssembler,
    pub null_stream: NullOStream,
    pub is_dry_run: bool,
    /// Just for allowing us to emit warnings. After visiting an Expression, if
    /// that Expression is a bitfield load, plus an optional inversion or an
    /// equality check with a constant, then that Expression will be present in
    /// this map. The Identifier associated is the bitfield struct that contains
    /// the value to load.
    pub bitfield_expressions: UnorderedMapIdentifier,
    /// For emitting warnings. Contains the current set of macros being inlined in
    /// calls to inline_macro.
    pub inlining_macros: UnorderedSetMacro,
    /// The contents of the debug macros output files. These contain all Torque
    /// macros that have been generated using the C++ backend with debug purpose.
    pub debug_macros_cc: stringstream,
    pub debug_macros_h: stringstream,
    pub output_type: OutputType,
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn construct(&self) {
        self.assembler.construct();

        self.null_stream.construct();

        self.m().bitfield_expressions = UnorderedMapIdentifier::new();

        self.m().inlining_macros = UnorderedSetMacro::new();

        self.debug_macros_cc.construct();

        self.debug_macros_h.construct();
        self.m().output_type = OutputType::CSA;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.debug_macros_h.destroy();
        self.debug_macros_cc.destroy();
        self.inlining_macros.destroy_3();
        self.bitfield_expressions.destroy_4();
        self.null_stream.destroy();
        self.assembler.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueBindingsManager {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelBindingsManager {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentCallable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentFileStreams {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentReturnValue {
    pub _empty: u8,
}

/// A BindingsManagersScope has to be active for local bindings to be created.
/// Shadowing an existing BindingsManagersScope by creating a new one hides all
/// existing bindings while the additional BindingsManagersScope is active.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsManagersScope {
    pub value_bindings_manager: ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>,
    pub label_bindings_manager: ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>,
}

impl rt::Destroy for BindingsManagersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingsManagersScope) { BindingsManagersScope::destroy(&*this) }
}

/// {StackScope} records the stack height at creation time and reconstructs it
/// when being destructed by emitting a {DeleteRangeInstruction}, except for
/// the slots protected by {StackScope::Yield}. Calling {Yield(v)} deletes all
/// slots above the initial stack height except for the slots of {v}, which are
/// moved to form the only slots above the initial height and marks them to
/// survive destruction of the {StackScope}. A typical pattern is the
/// following:
///
/// VisitResult result;
/// {
///   StackScope stack_scope(this);
///   // ... create temporary slots ...
///   result = stack_scope.Yield(surviving_slots);
/// }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitorStackScope {
    pub visitor: Ptr<ImplementationVisitor>,
    pub base: BottomOffset,
    pub closed: bool,
}

impl ImplementationVisitorStackScope {
    #[inline]
    pub unsafe fn new(visitor: Ptr<ImplementationVisitor>) -> Self {
        let mut this = Self { visitor, base: rt::room!(BottomOffset), closed: false };
        this.base = this.visitor.assembler().current_stack().above_top();
        this
    }

    #[inline]
    pub unsafe fn yield_(&self, ret: Ptr<VisitResult>, result: Ptr<VisitResult>) {
        rt::dcheck!(!self.closed);
        self.m().closed = true;
        if !result.is_on_stack() {
            if !rt::ok!(self.visitor.assembler().current_block_is_complete()) {
                rt::ok!(self.visitor.assembler().drop_to(self.base));
            }
            ret.construct_move(result);
            return;
        }
        // DCHECK_LE(base, result.stack_range().begin());
        // DCHECK_LE(result.stack_range().end(), visitor->assembler().current_stack().above_top());
        rt::ok!(self.visitor.assembler().drop_to(result.stack_range().end()));
        rt::ok!(self.visitor.assembler().delete_range(StackRange::new(self.base, result.stack_range().begin())));
        self.m().base = self.visitor.assembler().current_stack().above_top();
        ret.construct_with_stack_range(result.type_(), self.visitor.assembler().top_range(result.stack_range().size()));
    }

    #[inline]
    pub unsafe fn close(&self) {
        rt::dcheck!(!self.closed);
        self.m().closed = true;
        if !rt::ok!(self.visitor.assembler().current_block_is_complete()) {
            rt::ok!(self.visitor.assembler().drop_to(self.base));
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK_IMPLIES(!visitor->assembler().current_block_is_complete(), base ==
        //     visitor->assembler().current_stack().above_top());
        if !self.closed {
            rt::ok!(self.close(), rt::uncaught());
        }
    }
}

impl rt::Destroy for ImplementationVisitorStackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitorStackScope) {
        let _hidden = rt::hide_thrown();
        ImplementationVisitorStackScope::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakContinueActivator {
    pub break_binding: Binding<LocalLabel>,
    pub continue_binding: Binding<LocalLabel>,
}

impl BreakContinueActivator {
    #[inline]
    pub unsafe fn construct(&self, break_block: Ptr<Block>, continue_block: Ptr<Block>) {
        self.break_binding.construct(
            ContextualVariable::<LabelBindingsManager, BindingsManager<LocalLabel>>::get(),
            Ptr::to(&mut rt::scoped(string::with_value(*BREAK_LABEL_NAME.p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(LocalLabel::new(break_block, Ptr::to(&mut rt::scoped(TypeVector::new()).0))).0),
        );

        self.continue_binding.construct(
            ContextualVariable::<LabelBindingsManager, BindingsManager<LocalLabel>>::get(),
            Ptr::to(&mut rt::scoped(string::with_value(*CONTINUE_LABEL_NAME.p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(LocalLabel::new(continue_block, Ptr::to(&mut rt::scoped(TypeVector::new()).0))).0),
        );
    }
}

impl rt::Destroy for BreakContinueActivator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakContinueActivator) {
        let _hidden = rt::hide_thrown();
        BreakContinueActivator::destroy(&*this)
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn check_initializers_wellformed(
        &self,
        aggregate_name: Ptr<string>,
        aggregate_fields: Ptr<vector<Field, allocator<Field>>>,
        initializers: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>,
        ignore_first_field: bool,
    ) {
        let fields_offset = if ignore_first_field { 1i32 } else { 0i32 } as usize;
        let mut fields_size: usize = aggregate_fields.size().wrapping_sub(fields_offset);
        let mut i: usize = 0;
        while i < fields_size.min(initializers.size()) {
            let field_name = aggregate_fields.index(i + fields_offset).name_and_type.name.p();
            let found_name = initializers.index(i).name;
            if !eq(field_name, found_name.value.p()) {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        ({
                            error_i8_2::<Ptr<string>, Ptr<string>, 22, _, 15, _, 2>(
                                t.p(),
                                Ptr::new(rt::literal(b"Expected field name \"\0")),
                                field_name,
                                Ptr::new(rt::literal(b"\" instead of \"\0")),
                                found_name.value.p(),
                                Ptr::new(rt::literal(b"\"\0")),
                            );
                            t.live()
                        })
                        .position(found_name.pos)
                        .throw();
                        return rt::nothing();
                    }
                }
            }
            i += 1;
        }
        if fields_size != initializers.size() {
            {
                report_error_with_6_args::<usize, [i8; 10], _, [i8; 19], _, [i8; 8], usize>(
                    Ptr::new(rt::literal(b"expected \0")),
                    fields_size.p(),
                    Ptr::new(rt::literal(b" initializers for \0")),
                    aggregate_name,
                    Ptr::new(rt::literal(b" found \0")),
                    Ptr::to(&mut initializers.size()),
                );
                return rt::nothing();
            };
        }
    }

    #[inline]
    pub unsafe fn visit(&self, stmt: Ptr<TypeswitchStatement>) -> Ptr<Type> {
        // This should have been desugared before.
        unreachable!()
    }
}

impl BindingsManagersScope {
    #[inline]
    pub unsafe fn construct(&self) {
        self.value_bindings_manager.construct_2();

        self.label_bindings_manager.construct_2();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.label_bindings_manager.destroy_2();
        self.value_bindings_manager.destroy_2();
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn set_dry_run(&self, is_dry_run: bool) { self.m().is_dry_run = is_dry_run; }
}

impl BreakContinueActivator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.continue_binding.destroy();
        self.break_binding.destroy();
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn generate_call(
        &self,
        ret: Ptr<VisitResult>,
        callable_name: Ptr<string>,
        parameters: Ptr<Arguments>,
        specialization_types: Ptr<TypeVector>,
        tail_call: bool,
    ) {
        rt::ok!(self.generate_call_qualified_name(
            ret,
            Ptr::to(&mut rt::scoped(QualifiedName::new(Ptr::to(&mut rt::scoped(string::new_move(callable_name)).0))).0),
            Ptr::to(&mut rt::scoped(Arguments::new_move(parameters)).0),
            specialization_types,
            tail_call
        ));
    }

    #[inline]
    pub unsafe fn csa_ccfile(&self) -> Ptr<ostream> {
        let streams = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
        if !streams.is_null() {
            match self.output_type {
                OutputType::CSA => {
                    return streams.csa_ccfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
                }
                OutputType::CCDebug => {
                    return self.debug_macros_cc.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
                }
            }
        }
        self.null_stream.p().cast()
    }

    #[inline]
    pub unsafe fn csa_headerfile(&self) -> Ptr<ostream> {
        let streams = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
        if !streams.is_null() {
            match self.output_type {
                OutputType::CSA => {
                    return streams.csa_headerfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
                }
                OutputType::CCDebug => {
                    return self.debug_macros_h.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
                }
            }
        }
        self.null_stream.p().cast()
    }

    #[inline]
    pub unsafe fn rust_file(&self) -> Ptr<ostream> {
        let streams = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
        if !streams.is_null() {
            return streams.rust_file.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
        }
        self.null_stream.p().cast()
    }

    #[inline]
    pub unsafe fn assembler(&self) -> Ptr<CfgAssembler> { self.assembler.deref_mut_2() }

    #[inline]
    pub unsafe fn set_return_value(&self, return_value: Ptr<VisitResult>) {
        let current_return_value: Ptr<OptionalVisitResult> =
            ContextualVariable::<CurrentReturnValue, OptionalVisitResult>::get();
        // DCHECK_IMPLIES(current_return_value, *current_return_value == return_value);
        current_return_value.assign_value_visit_result(return_value);
    }

    #[inline]
    pub unsafe fn get_and_clear_return_value(&self, ret: Ptr<VisitResult>) {
        ret.construct_copy((*ContextualVariable::<CurrentReturnValue, OptionalVisitResult>::get()).deref_mut_2());
        let _return_value = rt::guard(ret);
        ContextualVariable::<CurrentReturnValue, OptionalVisitResult>::get().assign_2(NULLOPT);
        core::mem::forget(_return_value);
    }

    #[inline]
    pub unsafe fn write_file(&self, file: Ptr<string>, content: Ptr<string>) {
        if self.is_dry_run {
            return;
        }
        replace_file_contents_if_different(file, content);
    }

    #[inline]
    pub unsafe fn try_get_source_for_bitfield_expression(&self, expr: Ptr<Expression>) -> Ptr<Identifier> {
        let it: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeIdentifier>>> =
            self.bitfield_expressions.find_expression(expr.p());
        if eq_hash_const_iterator(it, self.bitfield_expressions.end()) {
            return Ptr::null();
        }
        it.arrow().second
    }

    #[inline]
    pub unsafe fn propagate_bitfield_mark(&self, original: Ptr<Expression>, derived: Ptr<Expression>) {
        let source: Ptr<Identifier> = self.try_get_source_for_bitfield_expression(original);
        if !source.is_null() {
            *self.bitfield_expressions.index_copy_4(derived.p()).m() = source;
        }
    }
}

impl rt::Destroy for ImplementationVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor) { ImplementationVisitor::destroy(&*this) }
}

pub static NEXT_UNIQUE_BINDING_INDEX: rt::Global<usize> = rt::Global::new(0);

pub static BUILTIN_INCLUDES_MARKER: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"// __BUILTIN_INCLUDES_MARKER__\n".as_ptr()));

pub unsafe fn base64_encode(ret: Ptr<string>, input: string_view) {
    *ret.m() = string::with_n(base64_length_from_binary(input.size(), BASE64_DEFAULT), 0, rt::zeroed!(allocator<i8>));
    let _output = rt::guard(ret);
    let written: usize = binary_to_base64(input.data().raw(), input.size(), ret.data_mut().raw(), BASE64_DEFAULT);
    // DCHECK_EQ(written, output.size());
    core::mem::forget(_output);
}

/// Returns the path of `file` as recorded in the Torque CLI invocation (with any
/// relative `../` or `./` prefixes stripped), preserving the repository root
/// prefix passed via `-v8-root` (e.g. `third_party/v8/HEAD/...`) so that
/// generated Kythe VNames match the paths indexed by Kythe extractors.
pub unsafe fn kythe_source_file_path(ret: Ptr<string>, file: SourceId) {
    rt::local!(abs_path, string);
    SourceFileMap::absolute_path(abs_path, file);
    let _abs_path = rt::guard(abs_path);
    let path: string_view = abs_path.to_basic_string_view();
    loop {
        if path.starts_with_str(c"../".p()) {
            path.remove_prefix(3);
        } else if path.starts_with_str(c"./".p()) {
            path.remove_prefix(2);
        } else if path.starts_with_str(c"/".p()) {
            path.remove_prefix(1);
        } else {
            break;
        }
    }
    *ret.m() = string::with_string_view(path, rt::zeroed!(allocator<i8>));
}

pub unsafe fn emit_kythe_inline_metadata(
    stream: Ptr<ostream>,
    rules: Ptr<vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>>,
) {
    if !GlobalContext::has_kythe_inline_metadata() || rules.empty() {
        return;
    }
    let corpus: Ptr<string> = GlobalContext::kythe_default_corpus();
    rt::local!(json, stringstream);
    json.construct();
    let _json = rt::guard(json);
    print_str(
        print_str(
            print_str(json.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{\n".p()),
            c"  \"type\": \"kythe0\",\n".p(),
        ),
        c"  \"meta\": [\n".p(),
    );
    {
        let mut i: usize = 0;
        while i < rules.size() {
            let rule_path = rules.index(i).vname_path.p();
            if i > 0 {
                print_str(json.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",\n".p());
            }
            if rules.index(i).is_call_anchor {
                print_str(print_str(print_str(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(json.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"    {\n".p()), c"      \"type\": \"anchor_anchor\",\n".p()), c"      \"target_begin\": ".p()).shl_usize(rules.index(i).begin), c",\n".p()), c"      \"target_end\": ".p()).shl_usize(rules.index(i).end), c",\n".p()), c"      \"source_begin\": ".p()).shl_usize(rules.index(i).source_begin), c",\n".p()), c"      \"source_end\": ".p()).shl_usize(rules.index(i).source_end), c",\n".p()), c"      \"edge\": \"/kythe/edge/ref/call\",\n".p()), c"      \"source_vname\": {\n".p()), c"        \"signature\": \"\",\n".p()), c"        \"corpus\": \"".p()), corpus), c"\",\n".p()), c"        \"path\": \"".p()), rule_path), c"\",\n".p()), c"        \"language\": \"torque\",\n".p()), c"        \"root\": \"\"\n".p()), c"      }\n".p()), c"    }".p());
            } else {
                print_str(print_str(print_str(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(print_str(json.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"    {\n".p()), c"      \"type\": \"anchor_defines\",\n".p()), c"      \"begin\": ".p()).shl_usize(rules.index(i).begin), c",\n".p()), c"      \"end\": ".p()).shl_usize(rules.index(i).end), c",\n".p()), c"      \"edge\": \"%/kythe/edge/generates\",\n".p()), c"      \"vname\": {\n".p()), c"        \"signature\": \"".p()), rules.index(i).vname_sig.p()), c"\",\n".p()), c"        \"corpus\": \"".p()), corpus), c"\",\n".p()), c"        \"path\": \"".p()), rule_path), c"\",\n".p()), c"        \"language\": \"torque\",\n".p()), c"        \"root\": \"\"\n".p()), c"      }\n".p()), c"    }".p());
            }
            i += 1;
        }
    }
    print_str(json.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  ]\n}\n".p());
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        print_str(
            print_string(
                print_str(
                    print_str(
                        print_str(
                            print_str(stream, c"\n#ifdef KYTHE_IS_RUNNING\n".p()),
                            c"#pragma kythe_inline_metadata \"v8_torque_metadata\"\n".p(),
                        ),
                        c"#endif\n".p(),
                    ),
                    c"// v8_torque_metadata ".p(),
                ),
                {
                    base64_encode(
                        t_2.p(),
                        ({
                            json.str(t.p());
                            t.live()
                        })
                        .to_basic_string_view(),
                    );
                    t_2.live()
                },
            ),
            c"\n".p(),
        );
    }
}

impl ImplementationVisitor {
    pub unsafe fn visit_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<Expression>) {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        scope.construct(expr.pos.p());
        let _scope = rt::guard(scope);
        match expr.kind {
            AstNodeKind::CallExpression => {
                rt::ok!(self.visit_call_expression(ret, CallExpression::cast(expr.cast()), false));
            }
            AstNodeKind::CallMethodExpression => {
                rt::ok!(self.visit_call_method_expression(ret, CallMethodExpression::cast(expr.cast())));
            }
            AstNodeKind::IntrinsicCallExpression => {
                rt::ok!(self.visit_intrinsic_call_expression(ret, IntrinsicCallExpression::cast(expr.cast())));
            }
            AstNodeKind::StructExpression => {
                rt::ok!(self.visit_struct_expression(ret, StructExpression::cast(expr.cast())));
            }
            AstNodeKind::LogicalOrExpression => {
                rt::ok!(self.visit_logical_or_expression(ret, LogicalOrExpression::cast(expr.cast())));
            }
            AstNodeKind::LogicalAndExpression => {
                rt::ok!(self.visit_logical_and_expression(ret, LogicalAndExpression::cast(expr.cast())));
            }
            AstNodeKind::SpreadExpression => {
                rt::ok!(self.visit_spread_expression(ret, SpreadExpression::cast(expr.cast())));
            }
            AstNodeKind::ConditionalExpression => {
                rt::ok!(self.visit_conditional_expression(ret, ConditionalExpression::cast(expr.cast())));
            }
            AstNodeKind::IdentifierExpression => {
                rt::ok!(self.visit_location_expression(ret, IdentifierExpression::cast(expr.cast()).cast()));
            }
            AstNodeKind::StringLiteralExpression => {
                rt::ok!(self.visit_string_literal_expression(ret, StringLiteralExpression::cast(expr.cast())));
            }
            AstNodeKind::IntegerLiteralExpression => {
                rt::ok!(self.visit_integer_literal_expression(ret, IntegerLiteralExpression::cast(expr.cast())));
            }
            AstNodeKind::FloatingPointLiteralExpression => {
                rt::ok!(
                    self.visit_floating_point_literal_expression(
                        ret,
                        FloatingPointLiteralExpression::cast(expr.cast())
                    )
                );
            }
            AstNodeKind::FieldAccessExpression => {
                rt::ok!(self.visit_field_access_expression(ret, FieldAccessExpression::cast(expr.cast())));
            }
            AstNodeKind::ElementAccessExpression => {
                rt::ok!(self.visit_location_expression(ret, ElementAccessExpression::cast(expr.cast()).cast()));
            }
            AstNodeKind::DereferenceExpression => {
                rt::ok!(self.visit_location_expression(ret, DereferenceExpression::cast(expr.cast()).cast()));
            }
            AstNodeKind::AssignmentExpression => {
                rt::ok!(self.visit_assignment_expression(ret, AssignmentExpression::cast(expr.cast())));
            }
            AstNodeKind::IncrementDecrementExpression => {
                rt::ok!(
                    self.visit_increment_decrement_expression(ret, IncrementDecrementExpression::cast(expr.cast()))
                );
            }
            AstNodeKind::NewExpression => {
                rt::ok!(self.visit_new_expression(ret, NewExpression::cast(expr.cast())));
            }
            AstNodeKind::AssumeTypeImpossibleExpression => {
                rt::ok!(
                    self.visit_assume_type_impossible_expression(
                        ret,
                        AssumeTypeImpossibleExpression::cast(expr.cast())
                    )
                );
            }
            AstNodeKind::StatementExpression => {
                rt::ok!(self.visit_statement_expression(ret, StatementExpression::cast(expr.cast())));
            }
            AstNodeKind::TryLabelExpression => {
                rt::ok!(self.visit_try_label_expression(ret, TryLabelExpression::cast(expr.cast())));
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_statement(&self, stmt: Ptr<Statement>) -> Ptr<Type> {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        scope.construct(stmt.pos.p());
        let _scope = rt::guard(scope);
        let _stack_scope = rt::scoped(ImplementationVisitorStackScope::new(self.p()));
        let result: Ptr<Type> = match stmt.kind {
            AstNodeKind::BlockStatement => rt::ok!(self.visit_block_statement(BlockStatement::cast(stmt.cast()))),
            AstNodeKind::ExpressionStatement => {
                rt::ok!(self.visit_expression_statement(ExpressionStatement::cast(stmt.cast())))
            }
            AstNodeKind::IfStatement => rt::ok!(self.visit_if_statement(IfStatement::cast(stmt.cast()))),
            AstNodeKind::WhileStatement => rt::ok!(self.visit_while_statement(WhileStatement::cast(stmt.cast()))),
            AstNodeKind::TypeswitchStatement => self.visit(TypeswitchStatement::cast(stmt.cast())),
            AstNodeKind::ForLoopStatement => {
                rt::ok!(self.visit_for_loop_statement(ForLoopStatement::cast(stmt.cast())))
            }
            AstNodeKind::BreakStatement => rt::ok!(self.visit_break_statement(BreakStatement::cast(stmt.cast()))),
            AstNodeKind::ContinueStatement => {
                rt::ok!(self.visit_continue_statement(ContinueStatement::cast(stmt.cast())))
            }
            AstNodeKind::ReturnStatement => rt::ok!(self.visit_return_statement(ReturnStatement::cast(stmt.cast()))),
            AstNodeKind::DebugStatement => rt::ok!(self.visit_debug_statement(DebugStatement::cast(stmt.cast()))),
            AstNodeKind::AssertStatement => rt::ok!(self.visit_assert_statement(AssertStatement::cast(stmt.cast()))),
            AstNodeKind::TailCallStatement => {
                rt::ok!(self.visit_tail_call_statement(TailCallStatement::cast(stmt.cast())))
            }
            AstNodeKind::VarDeclarationStatement => {
                rt::ok!(self.visit_var_declaration_statement(VarDeclarationStatement::cast(stmt.cast())))
            }
            AstNodeKind::GotoStatement => rt::ok!(self.visit_goto_statement(GotoStatement::cast(stmt.cast()))),
            _ => unreachable!(),
        };
        rt::dcheck!((result == TypeOracle::get_never_type()) == self.assembler().current_block_is_complete());
        result
    }

    pub unsafe fn begin_generated_files(&self) {
        rt::local!(contains_class_asserts, SetSourceId);
        contains_class_asserts.construct();
        let _contains_class_asserts = rt::guard(contains_class_asserts);
        {
            rt::local!(range, vector<Ptr<ClassType>, allocator<Ptr<ClassType>>>);
            TypeOracle::get_classes(range);
            let _range = rt::guard(range);
            for type_ in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                if type_.should_generate_cpp_object_layout_definition_asserts() {
                    contains_class_asserts
                        .insert_move_3::<__tree_node_2<SourceId>>(Ptr::to(&mut type_.attributed_to_file()));
                }
            }
        }
        {
            rt::local!(range, vector<SourceId, allocator<SourceId>>);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for source in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let streams: Ptr<PerFileStreams> = GlobalContext::generated_per_file(source);
                // Output beginning of CSA .cc file.
                let file = streams.csa_cc.p();
                let range_2: Ptr<SetCppInclude> = GlobalContext::cpp_includes();
                let begin: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> =
                    range_2.begin();
                let end: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> = range_2.end();
                while ne_tree_const_iterator(begin, end) {
                    let include: Ptr<CppInclude> = begin.deref();
                    if include.csa_selected() {
                        {
                            rt::temp!(t, string);
                            file.shl::<10>(Ptr::new(rt::literal(b"#include \0")))
                                .shl_string({
                                    string_literal_quote(t.p(), include.include_path.p());
                                    t.live()
                                })
                                .shl::<2>(Ptr::new(rt::literal(b"\n\0")));
                        }
                    }
                    begin.inc();
                }
                file.shl::<50>(Ptr::new(rt::literal(b"#include \"src/codegen/code-stub-assembler-inl.h\"\n\0")));
                file.shl::<23>(Ptr::new(rt::literal(b"// Required Builtins:\n\0")));
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    file.shl_string({
                        add_string(
                            t_2.p(),
                            {
                                add_str(t_3.p(), c"#include \"torque-generated/".p(), {
                                    rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t.p(), source));
                                    t.live()
                                });
                                t_3.live()
                            },
                            c"-tq-csa.h\"\n".p(),
                        );
                        t_2.live()
                    });
                }
                // Now that required include files are collected while generating the
                // file, we only know the full set at the end. Insert a marker here that
                // is replaced with the list of includes at the very end.
                // TODO(nicohartmann@): This is not the most beautiful way to do this,
                // replace once the cpp file builder is available, where this can be
                // handled easily.
                file.shl_str(*BUILTIN_INCLUDES_MARKER.p());
                file.shl::<2>(Ptr::new(rt::literal(b"\n\0")));
                streams.csa_cc.begin_namespace_with_name1(
                    Ptr::to(&mut rt::scoped(string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>))).0),
                );
                print_str(streams.csa_ccfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
                // Output beginning of CSA .h file.
                {
                    let file = streams.csa_header.p();
                    let mut header_define = rt::room!(string);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        add_string(
                            header_define.p(),
                            {
                                add_str(t_3.p(), c"V8_GEN_TORQUE_GENERATED_".p(), {
                                    underlinify_path(t_2.p(), {
                                        *t.p().m() = string::new_copy(SourceFileMap::path_from_v8_root(source));
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                t_3.live()
                            },
                            c"_CSA_H_".p(),
                        );
                    }
                    let _header_define = rt::guard(header_define.p());
                    streams.csa_header.begin_include_guard(header_define.p());
                    file.shl::<54>(Ptr::new(rt::literal(
                        b"#include \"src/builtins/torque-csa-header-includes.h\"\n\0",
                    )));
                    file.shl::<2>(Ptr::new(rt::literal(b"\n\0")));
                    streams.csa_header.begin_namespace_with_name1(
                        Ptr::to(&mut rt::scoped(string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>))).0),
                        Ptr::to(&mut rt::scoped(string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>))).0),
                    );
                    print_str(
                        streams.csa_headerfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"\n".p(),
                    );
                }
                // Output beginning of class definition .cc file.
                let file = streams.class_definition_cc.p();
                if contains_class_asserts.count_source_id(source.p()) != 0 {
                    {
                        rt::temp!(t, string);
                        file.shl::<11>(Ptr::new(rt::literal(b"#include \"\0")))
                            .shl_string({
                                rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t.p(), source));
                                t.live()
                            })
                            .shl::<6>(Ptr::new(rt::literal(b".h\"\n\n\0")));
                    }
                }
                streams.class_definition_cc.begin_namespace_with_name1(
                    Ptr::to(&mut rt::scoped(string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>))).0),
                );
                print_str(
                    streams.class_definition_ccfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"\n".p(),
                );
            }
        }
    }

    pub unsafe fn end_generated_files(&self) {
        {
            rt::local!(range, vector<SourceId, allocator<SourceId>>);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for file in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let streams: Ptr<PerFileStreams> = GlobalContext::generated_per_file(file);
                // Output ending of CSA .cc file.
                streams.csa_cc.end_namespace_with_name1(
                    Ptr::to(&mut rt::scoped(string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>))).0),
                );
                // Output ending of CSA .h file.
                {
                    let mut header_define = rt::room!(string);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        add_string(
                            header_define.p(),
                            {
                                add_str(t_3.p(), c"V8_GEN_TORQUE_GENERATED_".p(), {
                                    underlinify_path(t_2.p(), {
                                        *t.p().m() = string::new_copy(SourceFileMap::path_from_v8_root(file));
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                t_3.live()
                            },
                            c"_CSA_H_".p(),
                        );
                    }
                    let _header_define = rt::guard(header_define.p());
                    streams.csa_header.end_namespace_with_name1(
                        Ptr::to(&mut rt::scoped(string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>))).0),
                        Ptr::to(&mut rt::scoped(string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>))).0),
                    );
                    print_str(
                        streams.csa_headerfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"\n".p(),
                    );
                    emit_kythe_inline_metadata(
                        streams.csa_headerfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        streams.csa_header_rules.p(),
                    );
                    streams.csa_header.end_include_guard(header_define.p());
                }
                // Output ending of class definition .cc file.
                streams.class_definition_cc.end_namespace_with_name1(
                    Ptr::to(&mut rt::scoped(string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>))).0),
                );
            }
        }
    }

    pub unsafe fn begin_debug_macros_file(&self) {
        // TODO(torque-builer): Can use builder for debug_macros*_
        let source = self.debug_macros_cc.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>();
        let header = self.debug_macros_h.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>();
        print_str(source, c"#include \"torque-generated/debug-macros.h\"\n\n".p());
        print_str(source, c"\n".p());
        print_str(source, c"// The following includes are here to provide some constants definitions.\n".p());
        print_str(source, c"#include \"src/objects/swiss-name-dictionary.h\"\n".p());
        print_str(source, c"#include \"src/objects/ordered-hash-table.h\"\n".p());
        print_str(source, c"#include \"src/objects/prototype-info.h\"\n".p());
        print_str(source, c"\n".p());
        print_str(source, c"#include \"src/torque/runtime-support.h\"\n".p());
        print_str(source, c"#include \"tools/debug_helper/debug-macro-shims.h\"\n".p());
        print_str(source, c"#include \"include/v8-internal.h\"\n".p());
        print_str(source, c"\n".p());
        print_str(
            print_str(
                print_str(print_str(source, c"namespace v8 {\n".p()), c"namespace internal {\n".p()),
                c"namespace debug_helper_internal {\n".p(),
            ),
            c"\n".p(),
        );
        let header_define = c"V8_GEN_TORQUE_GENERATED_DEBUG_MACROS_H_".p();
        print_str(print_str(print_str(header, c"#ifndef ".p()), header_define), c"\n".p());
        print_str(print_str(print_str(header, c"#define ".p()), header_define), c"\n\n".p());
        print_str(header, c"#include \"tools/debug_helper/debug-helper-internal.h\"\n".p());
        print_str(header, c"#include \"src/numbers/integer-literal.h\"\n".p());
        print_str(header, c"\n".p());
        print_str(
            print_str(
                print_str(print_str(header, c"namespace v8 {\n".p()), c"namespace internal {\n".p()),
                c"namespace debug_helper_internal {\n".p(),
            ),
            c"\n".p(),
        );
    }

    pub unsafe fn end_debug_macros_file(&self) {
        // TODO(torque-builder): Can use builder for debug_macros*_
        let source = self.debug_macros_cc.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>();
        let header = self.debug_macros_h.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>();
        print_str(
            print_str(
                print_str(print_str(source, c"}  // namespace internal\n".p()), c"}  // namespace v8\n".p()),
                c"}  // namespace debug_helper_internal\n".p(),
            ),
            c"\n".p(),
        );
        print_str(
            print_str(
                print_str(print_str(header, c"\n}  // namespace internal\n".p()), c"}  // namespace v8\n".p()),
                c"}  // namespace debug_helper_internal\n".p(),
            ),
            c"\n".p(),
        );
        print_str(header, c"#endif  // V8_GEN_TORQUE_GENERATED_DEBUG_MACROS_H_\n".p());
    }
}

/// A constexpr value that only C++ knows.
pub unsafe fn cpp_constant(ret: Ptr<VisitResult>, type_: Ptr<Type>, cpp: Ptr<string>) {
    {
        rt::temp!(t, string);
        ret.construct(type_, {
            if GlobalContext::output_rust() {
                rt::ok!(RustBorder::constant(t.p(), type_, cpp));
            } else {
                *t.p().m() = string::new_copy(cpp);
            }
            t.live()
        });
    }
}

/// A constexpr string, for a literal in quotes, and back.
pub unsafe fn constexpr_string(ret: Ptr<string>, quoted: Ptr<string>) {
    if GlobalContext::output_rust() {
        RustBorder::string_literal(ret, quoted);
    } else {
        *ret.m() = string::new_copy(quoted);
    }
}

pub unsafe fn unquote_constexpr_string(ret: Ptr<string>, value: Ptr<string>) {
    {
        rt::temp!(t, string);
        string_literal_unquote(ret, {
            if GlobalContext::output_rust() {
                RustBorder::quoted_string(t.p(), value);
            } else {
                *t.p().m() = string::new_copy(value);
            }
            t.live()
        });
    }
}

impl ImplementationVisitor {
    pub unsafe fn visit_namespace_constant(&self, mut decl: Ptr<NamespaceConstant>) {
        rt::local!(signature, Signature);
        signature.construct_with_n(
            Ptr::to(&mut rt::scoped(NameVector::new()).0),
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
            Ptr::to(&mut rt::scoped(ParameterTypes { types: TypeVector::new(), var_args: false }).0),
            0,
            decl.type_(),
            Ptr::to(&mut rt::scoped(LabelDeclarationVector::new()).0),
            false,
        );
        let _signature = rt::guard(signature);
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        bindings_managers_scope.construct();
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::local!(f, Function);
        rt::ok!(self.generate_function(
            f,
            Ptr::null(),
            decl.external_name(),
            signature,
            Ptr::to(&mut rt::scoped(NameVector::new()).0),
            true,
            Ptr::null()
        ));
        let _f = rt::guard(f);
        f.print_declaration(self.csa_headerfile(), Function::AUTOMATIC_INDENTATION);
        {
            rt::temp!(t, function<*const __policy_storage, *mut ostream>);
            rt::ok!(f.print_definition(
                self.csa_ccfile(),
                {
                    t.p().construct(VisitClosure { this_: self.p(), decl: decl.p(), signature });
                    t.live()
                },
                0
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitClosure {
    pub this_: Ptr<ImplementationVisitor>,
    pub decl: Ptr<Ptr<NamespaceConstant>>,
    pub signature: Ptr<Signature>,
}

impl VisitClosure {
    #[inline]
    pub unsafe fn call(&self, stream: Ptr<ostream>) {
        print_str(stream, c"  compiler::CodeAssembler ca_(state_);\n".p());
        rt::dcheck!(!self.signature.return_type.is_void_or_never());
        {
            rt::temp!(t, Stack<Ptr<Type>>);
            rt::temp!(t_2, CfgAssembler);
            self.this_.assembler.assign_value({
                t_2.p().construct({
                    *t.p().m() = Stack::new();
                    t.live()
                });
                t_2.live()
            });
        }
        rt::local!(expression_result, VisitResult);
        rt::ok!(self.this_.visit_expression(expression_result, (*self.decl).body()));
        let _expression_result = rt::guard(expression_result);
        rt::local!(return_result, VisitResult);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(self.this_.generate_implicit_convert(return_result, self.signature.return_type, {
                t.p().construct_copy(expression_result);
                t.live()
            }));
        }
        let _return_result = rt::guard(return_result);
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::emit_constant(
                self.this_.rust_file(),
                *self.decl,
                rt::ok!(self.this_.assembler().result()),
                return_result
            ));
            self.this_.assembler.assign_2(NULLOPT);
            return;
        }
        rt::local!(csa_generator, CSAGenerator);
        csa_generator.construct(rt::ok!(self.this_.assembler().result()), stream, optional_2::from_nullopt_t(NULLOPT));
        let _csa_generator = rt::guard(csa_generator);
        rt::scoped!(
            Stack<string>,
            values = {
                rt::temp!(t, Stack<string>);
                rt::temp!(t_2, optional<Stack<string>, OptionalMoveBaseStringStack>);
                Stack::<string>::new_move(
                    (*{
                        rt::ok!(csa_generator.emit_graph(t_2.p(), {
                            *t.p().m() = Stack::new();
                            t.live()
                        }));
                        t_2.live()
                    })
                    .deref_move(),
                )
            }
        );
        self.this_.assembler.assign_2(NULLOPT);
        print_str(stream, c"  return ".p());
        {
            rt::temp!(t, VisitResult);
            rt::ok!(CSAGenerator::emit_csa_value(
                {
                    t.p().construct_copy(return_result);
                    t.live()
                },
                values.p(),
                stream
            ));
        }
        print_str(stream, c";".p());
    }
}

pub static VISIT_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(
    c"ZN2v88internal6torque21ImplementationVisitor5VisitEPNS1_17NamespaceConstantEE3$_0",
));

impl ImplementationVisitor {
    pub unsafe fn visit_type_alias(&self, alias: Ptr<TypeAlias>) {
        if alias.is_redeclaration() {
            return;
        }
        let class_type: Ptr<ClassType> = ClassType::dynamic_cast(rt::ok!(alias.type_()).cast());
        if !class_type.is_null() {
            if class_type.is_extern() && !class_type.nspace().is_default_namespace() {
                {
                    rt::temp!(t, MessageBuilder);
                    error_with_arg::<Ptr<[i8; 69]>, [i8; 69]>(
                        t.p(),
                        Ptr::new(rt::literal(
                            b"extern classes are currently only supported in the default namespace\0",
                        )),
                    );
                    t.live();
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroInliningScope {
    pub visitor: Ptr<ImplementationVisitor>,
    pub macro_: Ptr<Macro>,
}

impl MacroInliningScope {
    #[inline]
    pub unsafe fn new(visitor: Ptr<ImplementationVisitor>, macro_: Ptr<Macro>) -> Self {
        let this = Self { visitor, macro_ };
        if !this.visitor.inlining_macros.insert_copy_3(macro_.p()).second {
            // Recursive macro expansion would just keep going until stack overflow.
            // To avoid crashes, throw an error immediately.
            {
                report_error_with_2_args::<[i8; 25], _>(Ptr::new(rt::literal(b"Recursive macro call to \0")), macro_);
                return rt::nothing();
            };
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.visitor.inlining_macros.erase_value_ptr(self.macro_.p()); }
}

impl rt::Destroy for MacroInliningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MacroInliningScope) { MacroInliningScope::destroy(&*this) }
}

impl ImplementationVisitor {
    pub unsafe fn inline_macro(
        &self,
        ret: Ptr<VisitResult>,
        macro_: Ptr<Macro>,
        this_reference: Ptr<OptionalLocationReference>,
        arguments: Ptr<vector<VisitResult, allocator<VisitResult>>>,
        label_blocks: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>>,
    ) {
        let _macro_inlining_scope = rt::scoped(rt::ok!(MacroInliningScope::new(self.p(), macro_)));
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_scope.construct(macro_);
        let _current_scope = rt::guard(current_scope);
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        bindings_managers_scope.construct();
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, Ptr<Callable>>);
        current_callable.construct(macro_);
        let _current_callable = rt::guard(current_callable);
        rt::local!(current_return_value, ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>);
        current_return_value.construct_2();
        let _current_return_value = rt::guard(current_return_value);
        let signature: Ptr<Signature> = macro_.signature();
        let return_type = macro_.signature().return_type;
        let can_return = return_type != rt::ok!(TypeOracle::get_never_type());
        rt::scoped!(
            BlockBindings<LocalValue>,
            parameter_bindings = BlockBindings::<LocalValue>::new(ContextualVariable::<
                ValueBindingsManager,
                BindingsManager<LocalValue>,
            >::get())
        );
        rt::scoped!(
            BlockBindings<LocalLabel>,
            label_bindings = BlockBindings::<LocalLabel>::new(ContextualVariable::<
                LabelBindingsManager,
                BindingsManager<LocalLabel>,
            >::get())
        );
        // DCHECK_EQ(macro->signature().parameter_names.size(), arguments.size() + (this_reference ? 1 : 0));
        // DCHECK_EQ(this_reference.has_value(), macro->is_method());
        // Bind the this for methods. Methods that modify a struct-type "this" must
        // only be called if the this is in a variable, in which case the
        // LocalValue is non-const. Otherwise, the LocalValue used for the parameter
        // binding is const, and thus read-only, which will cause errors if
        // modified, e.g. when called by a struct method that sets the structs
        // fields. This prevents using temporary struct values for anything other
        // than read operations.
        if this_reference.to_bool_2() {
            rt::dcheck!(Declarable::is_method(&*macro_));
            {
                rt::temp!(t, string);
                rt::temp!(t_2, LocationReference);
                rt::temp!(t_3, LocalValue);
                rt::ok!(parameter_bindings.add(
                    {
                        *t.p().m() = string::with_value(*THIS_PARAMETER_NAME.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        t_3.p().construct({
                            t_2.p().construct_copy((*this_reference).deref_mut_2());
                            t_2.live()
                        });
                        t_3.live()
                    },
                    true
                ));
            }
            // TODO(v8:12261): Tracking 'this'-binding for kythe led to a few weird
            // issues. Review to fully support 'this' in methods.
        }
        let mut count: usize = 0;
        for arg in rt::each(arguments.begin().__i, arguments.end().__i) {
            if this_reference.to_bool_2() && count == signature.implicit_count {
                count = count.wrapping_add(1);
            }
            let mark_as_used = signature.implicit_count > count;
            let name = *macro_.parameter_names().index(count);
            count = count.wrapping_add(1);
            let binding: Ptr<Binding<LocalValue>> = {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, string);
                rt::temp!(t_3, LocationReference);
                rt::temp!(t_4, LocalValue);
                rt::ok!(parameter_bindings.add_identifier(
                    name,
                    {
                        t_4.p().construct({
                            LocationReference::temporary_with_temporary(
                                t_3.p(),
                                {
                                    t.p().construct_copy(arg);
                                    t.live()
                                },
                                {
                                    add_str_copy(t_2.p(), c"parameter ".p(), name.value.p());
                                    t_2.live()
                                },
                            );
                            t_3.live()
                        });
                        t_4.live()
                    },
                    mark_as_used
                ))
            };
            if GlobalContext::collect_kythe_data() {
                KytheData::add_binding_definition(binding);
            }
        }
        // DCHECK_EQ(label_blocks.size(), signature.labels.size());
        let mut i: usize = 0;
        while i < signature.labels.size() {
            let label_info: Ptr<LabelDeclaration> = signature.labels.index(i);
            let binding: Ptr<Binding<LocalLabel>> = rt::ok!(
                label_bindings.add_identifier(
                    label_info.name,
                    Ptr::to(
                        &mut rt::scoped(LocalLabel::new(
                            *label_blocks.index(i),
                            Ptr::to(&mut rt::scoped(TypeVector::new_copy_2(label_info.types.p())).0)
                        ))
                        .0
                    ),
                    false
                )
            );
            if GlobalContext::collect_kythe_data() {
                KytheData::add_binding_definition_local_label(binding);
            }
            i += 1;
        }
        let mut macro_end = Ptr::<Block>::null();
        rt::scoped!(
            optional<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>,
            macro_end_binding = optional::<Binding<LocalLabel>, OptionalMoveBaseLocalLabel>::new()
        );
        if can_return {
            rt::scoped!(Stack<Ptr<Type>>, stack = Stack::<Ptr<Type>>::new_copy(self.assembler().current_stack()));
            rt::local!(lowered_return_types, TypeVector);
            rt::ok!(lower_type(lowered_return_types, return_type));
            let _lowered_return_types = rt::guard(lowered_return_types);
            stack.push_many(lowered_return_types);
            if !return_type.dyn_is_constexpr() {
                {
                    rt::temp!(t, VisitResult);
                    self.set_return_value({
                        t.p().construct_with_stack_range(return_type, stack.top_range(lowered_return_types.size()));
                        t.live()
                    });
                }
            }
            // The stack copy used to initialize the _macro_end block is only used
            // as a template for the actual gotos generated by return statements. It
            // doesn't correspond to any real return values, and thus shouldn't contain
            // top types, because these would pollute actual return value types that get
            // unioned with them for return statements, erroneously forcing them to top.
            let mut i: Ptr<Ptr<Type>> = stack.begin_mut();
            while i != stack.end_mut() {
                if (*i).is_top_type() {
                    *i.m() = TopType::cast((*i).cast()).source_type();
                }
                i = i.add(1);
            }
            macro_end =
                self.assembler().new_block(Ptr::to(&mut rt::scoped(optional::from_value_stack(stack.p())).0), false);
            macro_end_binding.emplace(
                Ptr::to(&mut ContextualVariable::<LabelBindingsManager, BindingsManager<LocalLabel>>::get()),
                MACRO_END_LABEL_NAME.p(),
                Ptr::to(
                    &mut rt::scoped(LocalLabel::new(
                        macro_end,
                        Ptr::to(
                            &mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[
                                return_type,
                            ])))
                            .0,
                        ),
                    ))
                    .0,
                ),
            );
        } else {
            {
                rt::temp!(t, VisitResult);
                self.set_return_value({
                    rt::ok!(VisitResult::never_result(t.p()));
                    t.live()
                });
            }
        }
        let result: Ptr<Type> = rt::ok!(self.visit_statement(*(*Ptr::to(&mut macro_.body())).deref_move()));
        if result.is_never() {
            if !return_type.is_never() && !macro_.has_returns() {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                print_str(
                    print_string(
                        print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"macro ".p()),
                        macro_.readable_name(),
                    ),
                    c" that never returns must have return type never".p(),
                );
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            s.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        } else if return_type.is_never() {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            print_str(
                print_string(
                    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"macro ".p()),
                    macro_.readable_name(),
                ),
                c" has implicit return at end of its declartion but return type never".p(),
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        } else if !macro_.signature().return_type.is_void() {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            print_str(
                print_string(
                    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"macro ".p()),
                    macro_.readable_name(),
                ),
                c" expects to return a value but doesn't on all paths".p(),
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if !result.is_never() {
            rt::ok!(self.assembler().goto(macro_end));
        }
        if macro_.has_returns() || !result.is_never() {
            self.assembler().bind(macro_end);
        }
        self.get_and_clear_return_value(ret);
    }

    pub unsafe fn visit_macro_common(&self, macro_: Ptr<Macro>) {
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, Ptr<Callable>>);
        current_callable.construct(macro_);
        let _current_callable = rt::guard(current_callable);
        let signature: Ptr<Signature> = macro_.signature();
        let return_type = macro_.signature().return_type;
        let can_return = return_type != rt::ok!(TypeOracle::get_never_type());
        let has_return_value = can_return && return_type != rt::ok!(TypeOracle::get_void_type());
        rt::local!(f, Function);
        rt::ok!(self.generate_macro_function_declaration(f, macro_));
        let _f = rt::guard(f);
        f.print_declaration(self.csa_headerfile(), Function::AUTOMATIC_INDENTATION);
        print_str(self.csa_headerfile(), c"\n".p());
        rt::local!(csa_cc, File);
        csa_cc.construct(self.csa_ccfile());
        let _csa_cc = rt::guard(csa_cc);
        // Avoid multiple-definition errors since it is possible for multiple
        // generated -inl.inc files to all contain function definitions for the same
        // Torque macro.
        rt::scoped!(OptionalIncludeGuardScope, include_guard = OptionalIncludeGuardScope::new());
        if matches!(self.output_type, OutputType::CCDebug) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                include_guard.emplace(Ptr::to(&mut { csa_cc }), {
                    add_string_string(
                        t_3.p(),
                        {
                            *t.p().m() = string::with_value(c"V8_INTERNAL_DEFINED_".p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            macro_.dyn_cc_debug_name(t_2.p());
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
        }
        f.print_begin_definition(self.csa_ccfile(), 0);
        if matches!(self.output_type, OutputType::CSA) {
            print_str(self.csa_ccfile(), c"  compiler::CodeAssembler ca_(state_);\n".p());
            print_str(self.csa_ccfile(), c"  compiler::CodeAssembler::SourcePositionScope pos_scope(&ca_);\n".p());
        }
        rt::scoped!(Stack<string>, lowered_parameters = Stack::<string>::new());
        rt::scoped!(Stack<Ptr<Type>>, lowered_parameter_types = Stack::<Ptr<Type>>::new());
        rt::scoped!(vector<VisitResult, allocator<VisitResult>>, arguments = vector::<VisitResult, allocator<VisitResult>>::new());
        rt::local!(this_reference, OptionalLocationReference);
        this_reference.construct();
        let _this_reference = rt::guard(this_reference);
        let method: Ptr<Method> = Method::dynamic_cast(macro_.cast());
        if !method.is_null() {
            let this_type = method.aggregate_type().cast::<Type>();
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::ok!(self.lower_parameter(
                    this_type,
                    {
                        self.external_parameter_name(t_2.p(), {
                            *t.p().m() = string::with_value(*THIS_PARAMETER_NAME.p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    },
                    lowered_parameters.p()
                ));
            }
            let range: StackRange = {
                rt::temp!(t, TypeVector);
                lowered_parameter_types.push_many({
                    rt::ok!(lower_type(t.p(), this_type));
                    t.live()
                })
            };
            rt::local!(this_result, VisitResult);
            this_result.construct_with_stack_range(this_type, range);
            let _this_result = rt::guard(this_result);
            // For classes, mark 'this' as a temporary to prevent assignment to it.
            // Note that using a variable_access for non-class types is technically
            // incorrect because changes to the 'this' variable do not get reflected
            // to the caller. Therefore struct methods should always be inlined and a
            // C++ version should never be generated, since it would be incorrect.
            // However, in order to be able to type- and semantics-check even unused
            // struct methods, set the this_reference to be the local variable copy of
            // the passed-in this, which allows the visitor to at least find and report
            // errors.
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, string);
                rt::temp!(t_3, VisitResult);
                rt::temp!(t_4, LocationReference);
                this_reference.assign_value({
                    if this_type.is_class_type() {
                        LocationReference::temporary_with_temporary(
                            t_4.p(),
                            {
                                t.p().construct_copy(this_result);
                                t.live()
                            },
                            {
                                *t_2.p().m() = string::with_value(c"this parameter".p(), rt::zeroed!(allocator<i8>));
                                t_2.live()
                            },
                        );
                    } else {
                        LocationReference::variable_access(
                            t_4.p(),
                            {
                                t_3.p().construct_copy(this_result);
                                t_3.live()
                            },
                            optional_2::from_nullopt_t(NULLOPT),
                        );
                    }
                    t_4.live()
                });
            }
        }
        let mut i: usize = 0;
        while i < macro_.signature().parameter_names.size() {
            'next: {
                if this_reference.to_bool_2() && i == macro_.signature().implicit_count {
                    break 'next;
                }
                let name = (*macro_.parameter_names().index(i)).value.p();
                rt::local!(external_name, string);
                self.external_parameter_name(external_name, name);
                let _external_name = rt::guard(external_name);
                let type_ = *macro_.signature().types().index(i);
                if type_.dyn_is_constexpr() {
                    {
                        rt::temp!(t, VisitResult);
                        arguments.push_back_move_5({
                            t.p().construct(type_, external_name);
                            t.live()
                        });
                    }
                } else {
                    rt::ok!(self.lower_parameter(type_, external_name, lowered_parameters.p()));
                    let range: StackRange = {
                        rt::temp!(t, TypeVector);
                        lowered_parameter_types.push_many({
                            rt::ok!(lower_type(t.p(), type_));
                            t.live()
                        })
                    };
                    {
                        rt::temp!(t, VisitResult);
                        arguments.push_back_move_5({
                            t.p().construct_with_stack_range(type_, range);
                            t.live()
                        });
                    }
                }
            }
            i += 1;
        }
        // DCHECK_EQ(lowered_parameters.Size(), lowered_parameter_types.Size());
        {
            rt::temp!(t, Stack<Ptr<Type>>);
            rt::temp!(t_2, CfgAssembler);
            self.assembler.assign_value({
                t_2.p().construct({
                    *t.p().m() = Stack::new_copy(lowered_parameter_types.p());
                    t.live()
                });
                t_2.live()
            });
        }
        rt::scoped!(
            vector<Ptr<Block>, allocator<Ptr<Block>>>,
            label_blocks = vector::<Ptr<Block>, allocator<Ptr<Block>>>::new()
        );
        for label_info in rt::each(signature.labels.begin().__i, signature.labels.end().__i) {
            rt::scoped!(Stack<Ptr<Type>>, label_input_stack = Stack::<Ptr<Type>>::new());
            for type_ in rt::values(label_info.types.begin().__i, label_info.types.end().__i) {
                {
                    rt::temp!(t, TypeVector);
                    label_input_stack.push_many({
                        rt::ok!(lower_type(t.p(), type_));
                        t.live()
                    });
                }
            }
            let block: Ptr<Block> = self
                .assembler()
                .new_block(Ptr::to(&mut rt::scoped(optional::from_value_stack(label_input_stack.p())).0), false);
            label_blocks.push_back_copy_4(block);
        }
        rt::local!(return_value, VisitResult);
        {
            rt::temp!(t, OptionalLocationReference);
            rt::ok!(self.inline_macro(
                return_value,
                macro_,
                {
                    t.p().construct_copy_location_reference(this_reference);
                    t.live()
                },
                arguments.p(),
                label_blocks.p()
            ));
        }
        let _return_value = rt::guard(return_value);
        let end: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            rt::ok!(self.assembler().goto(end));
        }
        let mut i: usize = 0;
        while i < label_blocks.size() {
            {
                let label_block = *label_blocks.index_mut(i);
                let label_info: Ptr<LabelDeclaration> = signature.labels.index(i);
                self.assembler().bind(label_block);
                rt::scoped!(vector<string, allocator<string>>, label_parameter_variables = vector::<string, allocator<string>>::new());
                let mut j: usize = 0;
                while j < label_info.types.size() {
                    {
                        rt::temp!(t, string);
                        rt::ok!(self.lower_label_parameter(
                            *label_info.types.index(j),
                            {
                                self.external_label_parameter_name(t.p(), label_info.name.value.p(), j);
                                t.live()
                            },
                            label_parameter_variables.p()
                        ));
                    }
                    j += 1;
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    rt::temp!(t_3, GotoExternalInstruction);
                    rt::temp!(t_4, Instruction);
                    rt::ok!(self.assembler().emit({
                        *t_4.p().m() = Instruction::new::<GotoExternalInstruction>({
                            *t_3.p().m() = GotoExternalInstruction::new(
                                {
                                    self.external_label_name(t.p(), label_info.name.value.p());
                                    t.live()
                                },
                                {
                                    *t_2.p().m() = vector::new_move(label_parameter_variables.p());
                                    t_2.live()
                                },
                            );
                            t_3.live()
                        });
                        t_4.live()
                    }));
                }
            }
            i += 1;
        }
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            self.assembler().bind(end);
        }
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::emit_macro(
                self.rust_file(),
                macro_,
                rt::ok!(self.assembler().result()),
                lowered_parameters.p(),
                if has_return_value { return_value } else { Ptr::null() }
            ));
            self.assembler.assign_2(NULLOPT);
            return;
        }
        rt::scoped!(
            optional<Stack<string>, OptionalMoveBaseStringStack>,
            values = optional::<Stack<string>, OptionalMoveBaseStringStack>::new()
        );
        if matches!(self.output_type, OutputType::CCDebug) {
            rt::local!(cc_generator, CCGenerator);
            cc_generator.construct(rt::ok!(self.assembler().result()), self.csa_ccfile(), true);
            let _cc_generator = rt::guard(cc_generator);
            {
                rt::temp!(t, Stack<string>);
                rt::temp!(t_2, optional<Stack<string>, OptionalMoveBaseStringStack>);
                values.assign_move({
                    rt::ok!(cc_generator.emit_graph(t_2.p(), {
                        *t.p().m() = Stack::<string>::new_copy_string(lowered_parameters.p());
                        t.live()
                    }));
                    t_2.live()
                });
            }
        } else {
            rt::local!(csa_generator, CSAGenerator);
            csa_generator.construct(
                rt::ok!(self.assembler().result()),
                self.csa_ccfile(),
                optional_2::from_nullopt_t(NULLOPT),
            );
            let _csa_generator = rt::guard(csa_generator);
            {
                rt::temp!(t, Stack<string>);
                rt::temp!(t_2, optional<Stack<string>, OptionalMoveBaseStringStack>);
                values.assign_move({
                    rt::ok!(csa_generator.emit_graph(t_2.p(), {
                        *t.p().m() = Stack::<string>::new_copy_string(lowered_parameters.p());
                        t.live()
                    }));
                    t_2.live()
                });
            }
        }
        self.assembler.assign_2(NULLOPT);
        if has_return_value {
            print_str(self.csa_ccfile(), c"  return ".p());
            if matches!(self.output_type, OutputType::CCDebug) {
                print_str(self.csa_ccfile(), c"{d::MemoryAccessResult::kOk, ".p());
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(CCGenerator::emit_cc_value(
                        {
                            t.p().construct_copy(return_value);
                            t.live()
                        },
                        values.deref_mut(),
                        self.csa_ccfile()
                    ));
                }
                print_str(self.csa_ccfile(), c"}".p());
            } else {
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(CSAGenerator::emit_csa_value(
                        {
                            t.p().construct_copy(return_value);
                            t.live()
                        },
                        values.deref_mut(),
                        self.csa_ccfile()
                    ));
                }
            }
            print_str(self.csa_ccfile(), c";\n".p());
        }
        f.print_end_definition(self.csa_ccfile(), 0);
        __optional_destruct_base::<IncludeGuardScope>::reset_include_guard_scope(&include_guard.base);
    }

    pub unsafe fn visit_torque_macro(&self, macro_: Ptr<TorqueMacro>) {
        rt::ok!(self.visit_macro_common(macro_.cast()));
    }

    pub unsafe fn visit_method(&self, method: Ptr<Method>) {
        rt::dcheck!(!Callable::is_external(&*method));
        rt::ok!(self.visit_macro_common(method.cast()));
    }
}

pub unsafe fn add_parameter(
    ret: Ptr<string>,
    i: usize,
    builtin: Ptr<Builtin>,
    parameters: Ptr<Stack<string>>,
    parameter_types: Ptr<Stack<Ptr<Type>>>,
    parameter_bindings: Ptr<BlockBindings<LocalValue>>,
    mark_as_used: bool,
) {
    let name = *builtin.signature().parameter_names.index(i);
    let type_ = *builtin.signature().types().index(i);
    {
        rt::temp!(t, string);
        add_str(ret, c"parameter".p(), {
            to_string_usize(t.p().raw(), i);
            t.live()
        });
    }
    let _external_name = rt::guard(ret);
    parameters.push(Ptr::to(&mut rt::scoped(string::new_copy(ret)).0));
    let range: StackRange = {
        rt::temp!(t, TypeVector);
        parameter_types.push_many({
            rt::ok!(lower_type(t.p(), type_));
            t.live()
        })
    };
    let binding: Ptr<Binding<LocalValue>> = {
        rt::temp!(t, VisitResult);
        rt::temp!(t_2, string);
        rt::temp!(t_4, LocationReference);
        rt::temp!(t_3, LocalValue);
        rt::ok!((*parameter_bindings).add_identifier(
            name,
            {
                t_3.p().construct({
                    LocationReference::temporary_with_temporary(
                        t_4.p(),
                        {
                            t.p().construct_with_stack_range(type_, range);
                            t.live()
                        },
                        {
                            add_str_copy(t_2.p(), c"parameter ".p(), name.value.p());
                            t_2.live()
                        },
                    );
                    t_4.live()
                });
                t_3.live()
            },
            mark_as_used
        ))
    };
    if GlobalContext::collect_kythe_data() {
        KytheData::add_binding_definition(binding);
    }
    core::mem::forget(_external_name);
}

impl ImplementationVisitor {
    pub unsafe fn visit_builtin(&self, builtin: Ptr<Builtin>) {
        if builtin.is_external() {
            return;
        }
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_scope.construct(builtin);
        let _current_scope = rt::guard(current_scope);
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, Ptr<Callable>>);
        current_callable.construct(builtin);
        let _current_callable = rt::guard(current_callable);
        rt::local!(current_return_value, ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>);
        current_return_value.construct_2();
        let _current_return_value = rt::guard(current_return_value);
        let name: Ptr<string> = builtin.external_name();
        let signature: Ptr<Signature> = builtin.signature();
        print_str(self.csa_ccfile(), c"TF_BUILTIN(".p());
        let begin = self.csa_ccfile().tellp().to_i64() as usize;
        print_string(self.csa_ccfile(), name);
        let end = self.csa_ccfile().tellp().to_i64() as usize;
        if GlobalContext::has_kythe_inline_metadata()
            && ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::has_scope()
        {
            let ident_pos: SourcePosition = builtin.identifier_position();
            let streams = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
            if !streams.is_null() && ident_pos.is_valid() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, KytheInlineMetadata);
                    streams.csa_cc_rules.push_back_move_5({
                        KytheInlineMetadata::call_anchor(
                            t_2.p(),
                            begin,
                            end,
                            ident_pos.start.offset as usize,
                            ident_pos.end.offset as usize,
                            {
                                kythe_source_file_path(t.p(), ident_pos.source);
                                t.live()
                            },
                        );
                        t_2.live()
                    });
                }
            }
        }
        print_str(
            print_str(
                print_str(self.csa_ccfile(), c", CodeStubAssembler) {\n".p()),
                c"  compiler::CodeAssemblerState* state_ = state();".p(),
            ),
            c"  compiler::CodeAssembler ca_(state());\n".p(),
        );
        rt::scoped!(Stack<Ptr<Type>>, parameter_types = Stack::<Ptr<Type>>::new());
        rt::scoped!(Stack<string>, parameters = Stack::<string>::new());
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        bindings_managers_scope.construct();
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::scoped!(
            BlockBindings<LocalValue>,
            parameter_bindings = BlockBindings::<LocalValue>::new(ContextualVariable::<
                ValueBindingsManager,
                BindingsManager<LocalValue>,
            >::get())
        );
        if builtin.is_var_args_java_script() || builtin.is_fixed_args_java_script() {
            if builtin.is_var_args_java_script() {
                rt::dcheck!(signature.parameter_types.var_args);
                if signature.explicit_count() > 0 {
                    {
                        rt::temp!(t, MessageBuilder);
                        ({
                            error_with_arg::<Ptr<[i8; 45]>, [i8; 45]>(
                                t.p(),
                                Ptr::new(rt::literal(b"Cannot mix explicit parameters with varargs.\0")),
                            );
                            t.live()
                        })
                        .position((*signature.parameter_names.index(signature.implicit_count)).pos);
                    }
                }
                print_str(
                    print_str(self.csa_ccfile(), c"  TNode<Word32T> argc = UncheckedParameter<Word32T>(".p()),
                    c"Descriptor::kJSActualArgumentsCount);\n".p(),
                );
                print_str(
                    self.csa_ccfile(),
                    c"  TNode<IntPtrT> arguments_length(ChangeInt32ToIntPtr(UncheckedCast<Int32T>(argc)));\n".p(),
                );
                print_str(
                    self.csa_ccfile(),
                    c"  TNode<RawPtrT> arguments_frame = UncheckedCast<RawPtrT>(LoadFramePointer());\n".p(),
                );
                print_str(print_str(self.csa_ccfile(), c"  TorqueStructArguments torque_arguments(GetFrameArguments(arguments_frame, arguments_length, FrameArgumentsArgcType::kCountIncludesReceiver".p()), c"));\n".p());
                print_str(self.csa_ccfile(), c"  CodeStubArguments arguments(this, torque_arguments);\n".p());
                parameters.push(Ptr::to(
                    &mut rt::scoped(string::with_value(c"torque_arguments.frame".p(), rt::zeroed!(allocator<i8>))).0,
                ));
                parameters.push(Ptr::to(
                    &mut rt::scoped(string::with_value(c"torque_arguments.base".p(), rt::zeroed!(allocator<i8>))).0,
                ));
                parameters.push(Ptr::to(
                    &mut rt::scoped(string::with_value(c"torque_arguments.length".p(), rt::zeroed!(allocator<i8>))).0,
                ));
                parameters.push(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"torque_arguments.actual_count".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ));
                let arguments_type: Ptr<Type> = rt::ok!(TypeOracle::get_arguments_type());
                let range: StackRange = {
                    rt::temp!(t, TypeVector);
                    parameter_types.push_many({
                        rt::ok!(lower_type(t.p(), arguments_type));
                        t.live()
                    })
                };
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, LocationReference);
                    rt::temp!(t_5, LocalValue);
                    rt::ok!(parameter_bindings.add(
                        {
                            *t.p().m() = string::new_copy(signature.arguments_variable.deref());
                            t.live()
                        },
                        {
                            t_5.p().construct({
                                LocationReference::temporary_with_temporary(
                                    t_4.p(),
                                    {
                                        t_2.p().construct_with_stack_range(arguments_type, range);
                                        t_2.live()
                                    },
                                    {
                                        add_str_copy(t_3.p(), c"parameter ".p(), signature.arguments_variable.deref());
                                        t_3.live()
                                    },
                                );
                                t_4.live()
                            });
                            t_5.live()
                        },
                        true
                    ));
                }
            }
            let mut i: usize = 0;
            while i < signature.implicit_count {
                {
                    let param_name = (*signature.parameter_names.index(i)).value.p();
                    let param_pos = (*signature.parameter_names.index(i)).pos;
                    rt::local!(generated_name, string);
                    rt::ok!(add_parameter(
                        generated_name,
                        i,
                        builtin,
                        parameters.p(),
                        parameter_types.p(),
                        parameter_bindings.p(),
                        true
                    ));
                    let _generated_name = rt::guard(generated_name);
                    let actual_type = *signature.parameter_types.types.index(i);
                    rt::scoped!(TypeVector, expected_types = TypeVector::new());
                    if eq_str(param_name, c"context".p()) {
                        print_str(
                            print_str(
                                print_string(
                                    print_str(self.csa_ccfile(), c"  TNode<NativeContext> ".p()),
                                    generated_name,
                                ),
                                c" = UncheckedParameter<NativeContext>(".p(),
                            ),
                            c"Descriptor::kContext);\n".p(),
                        );
                        print_str(
                            print_string(print_str(self.csa_ccfile(), c"  USE(".p()), generated_name),
                            c");\n".p(),
                        );
                        expected_types.assign_initializer_list_initializer_list(initializer_list::<Ptr<Type>>::of(&[
                            rt::ok!(TypeOracle::get_native_context_type()),
                            rt::ok!(TypeOracle::get_context_type()),
                        ]));
                    } else if eq_str(param_name, c"receiver".p()) {
                        print_str(
                            print_str(
                                print_str(
                                    print_string(print_str(self.csa_ccfile(), c"  TNode<JSAny> ".p()), generated_name),
                                    c" = ".p(),
                                ),
                                if builtin.is_var_args_java_script() {
                                    c"arguments.GetReceiver()".p()
                                } else {
                                    c"UncheckedParameter<JSAny>(Descriptor::kReceiver)".p()
                                },
                            ),
                            c";\n".p(),
                        );
                        print_str(
                            print_string(print_str(self.csa_ccfile(), c"  USE(".p()), generated_name),
                            c");\n".p(),
                        );
                        expected_types.assign_initializer_list_initializer_list(initializer_list::<Ptr<Type>>::of(&[
                            rt::ok!(TypeOracle::get_js_any_type()),
                        ]));
                    } else if eq_str(param_name, c"newTarget".p()) {
                        print_str(
                            print_str(
                                print_string(print_str(self.csa_ccfile(), c"  TNode<JSAny> ".p()), generated_name),
                                c" = UncheckedParameter<JSAny>(".p(),
                            ),
                            c"Descriptor::kJSNewTarget);\n".p(),
                        );
                        print_str(
                            print_string(print_str(self.csa_ccfile(), c"  USE(".p()), generated_name),
                            c");\n".p(),
                        );
                        expected_types.assign_initializer_list_initializer_list(initializer_list::<Ptr<Type>>::of(&[
                            rt::ok!(TypeOracle::get_js_any_type()),
                        ]));
                    } else if eq_str(param_name, c"target".p()) {
                        print_str(
                            print_str(
                                print_string(print_str(self.csa_ccfile(), c"  TNode<JSFunction> ".p()), generated_name),
                                c" = UncheckedParameter<JSFunction>(".p(),
                            ),
                            c"Descriptor::kJSTarget);\n".p(),
                        );
                        print_str(
                            print_string(print_str(self.csa_ccfile(), c"  USE(".p()), generated_name),
                            c");\n".p(),
                        );
                        expected_types.assign_initializer_list_initializer_list(initializer_list::<Ptr<Type>>::of(&[
                            rt::ok!(TypeOracle::get_js_function_type()),
                        ]));
                    } else {
                        {
                            rt::temp!(t, MessageBuilder);
                            ({
                                error::<Ptr<string>, 32, _, 94>(t.p(), Ptr::new(rt::literal(b"Unexpected implicit parameter \"\0")), param_name, Ptr::new(rt::literal(b"\" for JavaScript calling convention, expected \"context\", \"receiver\", \"target\", or \"newTarget\"\0")));
                                t.live()
                            }).position(param_pos);
                        }
                        expected_types.assign_initializer_list_initializer_list(initializer_list::of(&[actual_type]));
                    }
                    if eq_wrap_iter::<Ptr<Type>>(
                        find_wrap_iter::<Ptr<Type>, _, *const Type>(
                            expected_types.begin_mut(),
                            expected_types.end_mut(),
                            actual_type.p(),
                        ),
                        expected_types.end_mut(),
                    ) {
                        {
                            rt::temp!(t, string);
                            let mut t_2 = rt::room!(ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>);
                            rt::temp!(t_3, MessageBuilder);
                            ({
                                rt::ok!(error_i8::<
                                    ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>,
                                    Ptr<Type>,
                                    64,
                                    _,
                                    15,
                                    ListPrintAdaptor<TypeVector, PrintListClosure<TypeVector>>,
                                    17,
                                    _,
                                >(
                                    t_3.p(),
                                    Ptr::new(rt::literal(
                                        b"According to JavaScript calling convention, expected parameter \0"
                                    )),
                                    param_name,
                                    Ptr::new(rt::literal(b" to have type \0")),
                                    {
                                        t_2 = print_list(expected_types.p(), {
                                            *t.p().m() = string::with_value(c" or ".p(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        });
                                        t_2.p()
                                    },
                                    Ptr::new(rt::literal(b" but found type \0")),
                                    actual_type
                                ));
                                t_3.live()
                            })
                            .position(param_pos);
                        }
                    }
                }
                i += 1;
            }
            let mut i = signature.implicit_count;
            while i < signature.parameter_names.size() {
                {
                    let parameter_name = (*signature.parameter_names.index(i)).value.p();
                    let type_ = *signature.types().index(i);
                    let mark_as_used = signature.implicit_count > i;
                    rt::local!(var, string);
                    rt::ok!(add_parameter(
                        var,
                        i,
                        builtin,
                        parameters.p(),
                        parameter_types.p(),
                        parameter_bindings.p(),
                        mark_as_used
                    ));
                    let _var = rt::guard(var);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(
                                                print_string(
                                                    print_str(
                                                        print_string(print_str(self.csa_ccfile(), c"  ".p()), {
                                                            rt::ok!(type_.get_generated_type_name(t.p()));
                                                            t.live()
                                                        }),
                                                        c" ".p(),
                                                    ),
                                                    var,
                                                ),
                                                c" = ".p(),
                                            ),
                                            c"UncheckedParameter<".p(),
                                        ),
                                        {
                                            rt::ok!(type_.get_generated_t_node_type_name(t_2.p()));
                                            t_2.live()
                                        },
                                    ),
                                    c">(Descriptor::k".p(),
                                ),
                                {
                                    camelify_string(t_3.p(), parameter_name);
                                    t_3.live()
                                },
                            ),
                            c");\n".p(),
                        );
                    }
                    print_str(print_string(print_str(self.csa_ccfile(), c"  USE(".p()), var), c");\n".p());
                }
                i += 1;
            }
        } else {
            rt::dcheck!(builtin.is_stub());
            let mut i: usize = 0;
            while i < signature.parameter_names.size() {
                {
                    let parameter_name = (*signature.parameter_names.index(i)).value.p();
                    let type_ = *signature.types().index(i);
                    let mark_as_used = signature.implicit_count > i;
                    rt::local!(var, string);
                    rt::ok!(add_parameter(
                        var,
                        i,
                        builtin,
                        parameters.p(),
                        parameter_types.p(),
                        parameter_bindings.p(),
                        mark_as_used
                    ));
                    let _var = rt::guard(var);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(
                                                print_string(
                                                    print_str(
                                                        print_string(print_str(self.csa_ccfile(), c"  ".p()), {
                                                            rt::ok!(type_.get_generated_type_name(t.p()));
                                                            t.live()
                                                        }),
                                                        c" ".p(),
                                                    ),
                                                    var,
                                                ),
                                                c" = ".p(),
                                            ),
                                            c"UncheckedParameter<".p(),
                                        ),
                                        {
                                            rt::ok!(type_.get_generated_t_node_type_name(t_2.p()));
                                            t_2.live()
                                        },
                                    ),
                                    c">(Descriptor::k".p(),
                                ),
                                {
                                    camelify_string(t_3.p(), parameter_name);
                                    t_3.live()
                                },
                            ),
                            c");\n".p(),
                        );
                    }
                    print_str(print_string(print_str(self.csa_ccfile(), c"  USE(".p()), var), c");\n".p());
                }
                i += 1;
            }
        }
        if {
            rt::temp!(t, OptionalStringBasicString);
            ({
                builtin.use_counter_name(t.p());
                t.live()
            })
            .to_bool()
        } {
            // DCHECK(!signature.parameter_types.types.empty());
            // DCHECK(signature.parameter_types.types[0] == TypeOracle::get_native_context_type() ||
            //     signature.parameter_types.types[0] == TypeOracle::get_context_type());
            {
                rt::temp!(t, OptionalStringBasicString);
                print_str(
                    print_string(
                        print_str(
                            print_str(
                                print_str(self.csa_ccfile(), c"  CodeStubAssembler(state_).CallRuntime(".p()),
                                c"Runtime::kIncrementUseCounter, parameter0, ".p(),
                            ),
                            c"CodeStubAssembler(state_).SmiConstant(".p(),
                        ),
                        (*{
                            builtin.use_counter_name(t.p());
                            t.live()
                        })
                        .deref_move(),
                    ),
                    c"));\n".p(),
                );
            }
        }
        {
            rt::temp!(t, Stack<Ptr<Type>>);
            rt::temp!(t_2, CfgAssembler);
            self.assembler.assign_value({
                t_2.p().construct({
                    *t.p().m() = Stack::new_copy(parameter_types.p());
                    t.live()
                });
                t_2.live()
            });
        }
        let body_result: Ptr<Type> = rt::ok!(self.visit_statement(*(*Ptr::to(&mut builtin.body())).deref_move()));
        if body_result != rt::ok!(TypeOracle::get_never_type()) {
            {
                report_error_with_arg::<Ptr<[i8; 59]>, [i8; 59]>(Ptr::new(rt::literal(
                    b"control reaches end of builtin, expected return of a value\0",
                )));
                return rt::nothing();
            };
        }
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::emit_builtin(self.rust_file(), builtin, rt::ok!(self.assembler().result())));
            self.assembler.assign_2(NULLOPT);
            return;
        }
        rt::local!(csa_generator, CSAGenerator);
        csa_generator.construct(
            rt::ok!(self.assembler().result()),
            self.csa_ccfile(),
            optional_2::<BuiltinKind>::from_value(builtin.kind()),
        );
        let _csa_generator = rt::guard(csa_generator);
        {
            rt::temp!(t, Stack<string>);
            rt::temp!(t_2, optional<Stack<string>, OptionalMoveBaseStringStack>);
            rt::ok!(csa_generator.emit_graph(t_2.p(), {
                *t.p().m() = Stack::<string>::new_copy_string(parameters.p());
                t.live()
            }));
            t_2.live();
        }
        self.assembler.assign_2(NULLOPT);
        print_str(self.csa_ccfile(), c"}\n\n".p());
    }

    pub unsafe fn visit_var_declaration_statement(&self, stmt: Ptr<VarDeclarationStatement>) -> Ptr<Type> {
        rt::scoped!(
            BlockBindings<LocalValue>,
            block_bindings = BlockBindings::<LocalValue>::new(ContextualVariable::<
                ValueBindingsManager,
                BindingsManager<LocalValue>,
            >::get())
        );
        rt::ok!(self.visit_var_declaration_statement_with_block_bindings(stmt, block_bindings.p()))
    }

    pub unsafe fn visit_var_declaration_statement_with_block_bindings(
        &self,
        stmt: Ptr<VarDeclarationStatement>,
        block_bindings: Ptr<BlockBindings<LocalValue>>,
    ) -> Ptr<Type> {
        // const qualified variables are required to be initialized properly.
        if stmt.const_qualified && !stmt.initializer.to_bool() {
            {
                report_error::<Ptr<Ptr<Identifier>>, 17, _, 22>(
                    Ptr::new(rt::literal(b"local constant \"\0")),
                    stmt.name.p(),
                    Ptr::new(rt::literal(b"\" is not initialized.\0")),
                );
                return rt::nothing();
            };
        }
        let mut type_: optional_2<Ptr<Type>> = optional_2::<Ptr<Type>>::new();
        if stmt.type_.to_bool() {
            type_ = optional_2::<Ptr<Type>>::from_value(rt::ok!(TypeVisitor::compute_type(*stmt.type_.deref_mut())));
        }
        rt::scoped!(OptionalVisitResult, init_result = OptionalVisitResult::new());
        if stmt.initializer.to_bool() {
            rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
            {
                rt::temp!(t, VisitResult);
                init_result.assign_value_visit_result({
                    rt::ok!(self.visit_expression(t.p(), *stmt.initializer.deref_mut()));
                    t.live()
                });
            }
            if type_.to_bool() {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    init_result.assign_value_visit_result({
                        rt::ok!(self.generate_implicit_convert(t_2.p(), *type_.deref_mut(), {
                            t.p().construct_copy(init_result.deref_mut_2());
                            t.live()
                        }));
                        t_2.live()
                    });
                }
            }
            type_ = optional_2::<Ptr<Type>>::from_value(init_result.arrow_mut().type_());
            if (*type_.deref_mut()).dyn_is_constexpr() && !stmt.const_qualified {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, MessageBuilder);
                    {
                        ({
                            error_i8_2::<Ptr<string>, string, 44, _, 22, string, 3>(
                                t_2.p(),
                                Ptr::new(rt::literal(b"Use 'const' instead of 'let' for variable '\0")),
                                stmt.name.value.p(),
                                Ptr::new(rt::literal(b"' of constexpr type '\0")),
                                {
                                    rt::ok!((*type_.deref_mut()).to_string(t.p()));
                                    t.live()
                                },
                                Ptr::new(rt::literal(b"'.\0")),
                            );
                            t_2.live()
                        })
                        .position(stmt.name.pos)
                        .throw();
                        return rt::nothing();
                    }
                }
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                init_result.assign_value_visit_result({
                    rt::ok!(scope.yield_(t_2.p(), {
                        t.p().construct_copy(init_result.deref_mut_2());
                        t.live()
                    }));
                    t_2.live()
                });
            }
        } else {
            // DCHECK(type.has_value());
            if (*type_.deref_mut()).dyn_is_constexpr() {
                {
                    report_error_with_arg::<Ptr<[i8; 40]>, [i8; 40]>(Ptr::new(rt::literal(
                        b"constexpr variables need an initializer\0",
                    )));
                    return rt::nothing();
                };
            }
            rt::local!(lowered_types, TypeVector);
            rt::ok!(lower_type(lowered_types, *type_.deref_mut()));
            let _lowered_types = rt::guard(lowered_types);
            for t in rt::values(lowered_types.begin_mut().__i, lowered_types.end_mut().__i) {
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_8, string);
                    rt::temp!(t_9, PushUninitializedInstruction);
                    rt::temp!(t_10, Instruction);
                    rt::ok!(self.assembler().emit({
                        *t_10.p().m() = Instruction::new::<PushUninitializedInstruction>({
                            *t_9.p().m() = PushUninitializedInstruction::new(
                                TypeOracle::get_top_type(
                                    {
                                        add_string_string(
                                            t_8.p(),
                                            {
                                                add_string(
                                                    t_6.p(),
                                                    {
                                                        add_string_string(
                                                            t_5.p(),
                                                            {
                                                                add_string(
                                                                    t_3.p(),
                                                                    {
                                                                        add_str_copy(
                                                                            t_2.p(),
                                                                            c"uninitialized variable '".p(),
                                                                            stmt.name.value.p(),
                                                                        );
                                                                        t_2.live()
                                                                    },
                                                                    c"' of type ".p(),
                                                                );
                                                                t_3.live()
                                                            },
                                                            {
                                                                rt::ok!(t.to_string(t_4.p()));
                                                                t_4.live()
                                                            },
                                                        );
                                                        t_5.live()
                                                    },
                                                    c" originally defined at ".p(),
                                                );
                                                t_6.live()
                                            },
                                            {
                                                position_as_string(t_7.p(), stmt.pos);
                                                t_7.live()
                                            },
                                        );
                                        t_8.live()
                                    },
                                    t,
                                )
                                .cast(),
                            );
                            t_9.live()
                        });
                        t_10.live()
                    }));
                }
            }
            {
                rt::temp!(t, VisitResult);
                init_result.assign_value_visit_result({
                    t.p().construct_with_stack_range(
                        *type_.deref_mut(),
                        self.assembler().top_range(lowered_types.size()),
                    );
                    t.live()
                });
            }
        }
        rt::local!(ref_, LocationReference);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, string);
            rt::temp!(t_3, VisitResult);
            if stmt.const_qualified {
                LocationReference::temporary_with_temporary(
                    ref_,
                    {
                        t.p().construct_copy(init_result.deref_mut_2());
                        t.live()
                    },
                    {
                        add_str_copy(t_2.p(), c"const ".p(), stmt.name.value.p());
                        t_2.live()
                    },
                );
            } else {
                LocationReference::variable_access(
                    ref_,
                    {
                        t_3.p().construct_copy(init_result.deref_mut_2());
                        t_3.live()
                    },
                    optional_2::from_nullopt_t(NULLOPT),
                );
            }
        }
        let _ref = rt::guard(ref_);
        {
            rt::temp!(t, LocationReference);
            rt::temp!(t_2, LocalValue);
            rt::ok!((*block_bindings).add_identifier(
                stmt.name,
                {
                    t_2.p().construct({
                        t.p().construct_move(ref_);
                        t.live()
                    });
                    t_2.live()
                },
                false
            ));
        }
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_tail_call_statement(&self, stmt: Ptr<TailCallStatement>) -> Ptr<Type> {
        rt::temp!(t, VisitResult);
        ({
            rt::ok!(self.visit_call_expression(t.p(), stmt.call, true));
            t.live()
        })
        .type_()
    }

    pub unsafe fn visit_conditional_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<ConditionalExpression>) {
        let true_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            false,
        );
        let false_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            false,
        );
        let done_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        let true_conversion_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        rt::ok!(self.generate_expression_branch(expr.condition, true_block, false_block));
        *ret.m() = VisitResult::new();
        let _left = rt::guard(ret);
        rt::scoped!(VisitResult, right = VisitResult::new());
        {
            // The code for both paths of the conditional need to be generated first
            // before evaluating the conditional expression because the common type of
            // the result of both the true and false of the condition needs to be known
            // to convert both branches to a common type.
            self.assembler().bind(true_block);
            rt::scoped!(ImplementationVisitorStackScope, left_scope = ImplementationVisitorStackScope::new(self.p()));
            {
                rt::temp!(t, VisitResult);
                ret.assign_move({
                    rt::ok!(self.visit_expression(t.p(), expr.if_true));
                    t.live()
                });
            }
            rt::ok!(self.assembler().goto(true_conversion_block));
            let common_type: Ptr<Type>;
            {
                self.assembler().bind(false_block);
                rt::scoped!(
                    ImplementationVisitorStackScope,
                    right_scope = ImplementationVisitorStackScope::new(self.p())
                );
                {
                    rt::temp!(t, VisitResult);
                    right.assign_move({
                        rt::ok!(self.visit_expression(t.p(), expr.if_false));
                        t.live()
                    });
                }
                common_type = rt::ok!(self.get_common_type(ret.type_(), right.type_()));
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_3, VisitResult);
                    right.assign_move({
                        rt::ok!(right_scope.yield_(t_3.p(), {
                            rt::ok!(self.generate_implicit_convert(t_2.p(), common_type, {
                                t.p().construct_copy(right.p());
                                t.live()
                            }));
                            t_2.live()
                        }));
                        t_3.live()
                    });
                }
                rt::ok!(self.assembler().goto(done_block));
            }
            self.assembler().bind(true_conversion_block);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, VisitResult);
                ret.assign_move({
                    rt::ok!(left_scope.yield_(t_3.p(), {
                        rt::ok!(self.generate_implicit_convert(t_2.p(), common_type, {
                            t.p().construct_copy(ret);
                            t.live()
                        }));
                        t_2.live()
                    }));
                    t_3.live()
                });
            }
            rt::ok!(self.assembler().goto(done_block));
        }
        self.assembler().bind(done_block);
        let _cmp: bool = cmp_eq_impl_visit_result(ret, right.p());
        rt::check!(_cmp, v8_fatal, c"left == right");
        core::mem::forget(_left);
    }

    pub unsafe fn visit_logical_or_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<LogicalOrExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, outer_scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(left_result, VisitResult);
        rt::ok!(self.visit_expression(left_result, expr.left));
        let _left_result = rt::guard(left_result);
        if left_result.type_().is_constexpr_bool() {
            rt::local!(right_result, VisitResult);
            rt::ok!(self.visit_expression(right_result, expr.right));
            let _right_result = rt::guard(right_result);
            if !right_result.type_().is_constexpr_bool() {
                {
                    report_error_with_arg::<Ptr<[i8; 63]>, [i8; 63]>(Ptr::new(rt::literal(
                        b"expected type constexpr bool on right-hand side of operator ||\0",
                    )));
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_5, string);
                ret.construct(rt::ok!(TypeOracle::get_constexpr_bool_type()), {
                    add_string(
                        t_5.p(),
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string(
                                        t_3.p(),
                                        {
                                            add_string_string_copy(
                                                t_4.p(),
                                                {
                                                    *t.p().m() =
                                                        string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                    t.live()
                                                },
                                                left_result.constexpr_value(),
                                            );
                                            t_4.live()
                                        },
                                        c" || ".p(),
                                    );
                                    t_3.live()
                                },
                                right_result.constexpr_value(),
                            );
                            t_2.live()
                        },
                        c")".p(),
                    );
                    t_5.live()
                });
            }
            return;
        }
        let true_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        let false_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        let done_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            left_result.assign_move({
                rt::ok!(self.generate_implicit_convert(t_2.p(), rt::ok!(TypeOracle::get_bool_type()), {
                    t.p().construct_copy(left_result);
                    t.live()
                }));
                t_2.live()
            });
        }
        rt::ok!(self.generate_branch(left_result, true_block, false_block));
        self.assembler().bind(true_block);
        rt::local!(true_result, VisitResult);
        rt::ok!(self.generate_bool_constant(true_result, true));
        let _true_result = rt::guard(true_result);
        rt::ok!(self.assembler().goto(done_block));
        self.assembler().bind(false_block);
        rt::scoped!(VisitResult, false_result = VisitResult::new());
        {
            rt::scoped!(
                ImplementationVisitorStackScope,
                false_block_scope = ImplementationVisitorStackScope::new(self.p())
            );
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, VisitResult);
                false_result.assign_move({
                    rt::ok!(false_block_scope.yield_(t_3.p(), {
                        rt::ok!(self.generate_implicit_convert(t_2.p(), rt::ok!(TypeOracle::get_bool_type()), {
                            rt::ok!(self.visit_expression(t.p(), expr.right));
                            t.live()
                        }));
                        t_2.live()
                    }));
                    t_3.live()
                });
            }
        }
        rt::ok!(self.assembler().goto(done_block));
        self.assembler().bind(done_block);
        rt::dcheck!((*true_result).eq(false_result.p()));
        {
            rt::temp!(t, VisitResult);
            rt::ok!(outer_scope.yield_(ret, {
                t.p().construct_copy(true_result);
                t.live()
            }));
        }
    }

    pub unsafe fn visit_logical_and_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<LogicalAndExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, outer_scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(left_result, VisitResult);
        rt::ok!(self.visit_expression(left_result, expr.left));
        let _left_result = rt::guard(left_result);
        if left_result.type_().is_constexpr_bool() {
            rt::local!(right_result, VisitResult);
            rt::ok!(self.visit_expression(right_result, expr.right));
            let _right_result = rt::guard(right_result);
            if !right_result.type_().is_constexpr_bool() {
                {
                    report_error_with_arg::<Ptr<[i8; 63]>, [i8; 63]>(Ptr::new(rt::literal(
                        b"expected type constexpr bool on right-hand side of operator &&\0",
                    )));
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_5, string);
                ret.construct(rt::ok!(TypeOracle::get_constexpr_bool_type()), {
                    add_string(
                        t_5.p(),
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string(
                                        t_3.p(),
                                        {
                                            add_string_string_copy(
                                                t_4.p(),
                                                {
                                                    *t.p().m() =
                                                        string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                                                    t.live()
                                                },
                                                left_result.constexpr_value(),
                                            );
                                            t_4.live()
                                        },
                                        c" && ".p(),
                                    );
                                    t_3.live()
                                },
                                right_result.constexpr_value(),
                            );
                            t_2.live()
                        },
                        c")".p(),
                    );
                    t_5.live()
                });
            }
            return;
        }
        let true_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        let false_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        let done_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            left_result.assign_move({
                rt::ok!(self.generate_implicit_convert(t_2.p(), rt::ok!(TypeOracle::get_bool_type()), {
                    t.p().construct_copy(left_result);
                    t.live()
                }));
                t_2.live()
            });
        }
        rt::ok!(self.generate_branch(left_result, true_block, false_block));
        self.assembler().bind(true_block);
        rt::scoped!(VisitResult, true_result = VisitResult::new());
        {
            rt::scoped!(
                ImplementationVisitorStackScope,
                true_block_scope = ImplementationVisitorStackScope::new(self.p())
            );
            rt::local!(right_result, VisitResult);
            rt::ok!(self.visit_expression(right_result, expr.right));
            let _right_result = rt::guard(right_result);
            if !self.try_get_source_for_bitfield_expression(expr.left).is_null()
                && !self.try_get_source_for_bitfield_expression(expr.right).is_null()
                && eq(
                    self.try_get_source_for_bitfield_expression(expr.left).value.p(),
                    self.try_get_source_for_bitfield_expression(expr.right).value.p(),
                )
            {
                {
                    rt::temp!(t, MessageBuilder);
                    lint_2::<107>(t.p(), Ptr::new(rt::literal(b"Please use & rather than && when checking multiple bitfield values, to avoid complexity in generated code.\0")));
                    t.live();
                }
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, VisitResult);
                true_result.assign_move({
                    rt::ok!(true_block_scope.yield_(t_3.p(), {
                        rt::ok!(self.generate_implicit_convert(t_2.p(), rt::ok!(TypeOracle::get_bool_type()), {
                            t.p().construct_copy(right_result);
                            t.live()
                        }));
                        t_2.live()
                    }));
                    t_3.live()
                });
            }
        }
        rt::ok!(self.assembler().goto(done_block));
        self.assembler().bind(false_block);
        rt::local!(false_result, VisitResult);
        rt::ok!(self.generate_bool_constant(false_result, false));
        let _false_result = rt::guard(false_result);
        rt::ok!(self.assembler().goto(done_block));
        self.assembler().bind(done_block);
        rt::dcheck!(true_result.eq(false_result));
        {
            rt::temp!(t, VisitResult);
            rt::ok!(outer_scope.yield_(ret, {
                t.p().construct_copy(true_result.p());
                t.live()
            }));
        }
    }

    pub unsafe fn visit_increment_decrement_expression(
        &self,
        ret: Ptr<VisitResult>,
        expr: Ptr<IncrementDecrementExpression>,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(location_ref, LocationReference);
        rt::ok!(self.get_location_reference(location_ref, expr.location));
        let _location_ref = rt::guard(location_ref);
        rt::local!(current_value, VisitResult);
        rt::ok!(self.generate_fetch_from_location(current_value, location_ref));
        let _current_value = rt::guard(current_value);
        rt::local!(one, VisitResult);
        one.construct(
            rt::ok!(TypeOracle::get_const_int31_type()),
            Ptr::to(&mut rt::scoped(string::with_value(c"1".p(), rt::zeroed!(allocator<i8>))).0),
        );
        let _one = rt::guard(one);
        rt::scoped!(Arguments, args = Arguments::new());
        {
            rt::temp!(t, [VisitResult; 2]);
            rt::temp!(t_2, VisitResultVector);
            args.parameters.assign_move({
                *t_2.p().m() = VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                    ({
                        {
                            let a = t.p().cast::<VisitResult>();
                            a.construct_copy(current_value);

                            a.add(1).construct_copy(one);
                        }
                        t.live()
                    })
                    .raw(),
                ));
                t_2.live()
            });
        }
        let mut assignment_value = rt::room!(VisitResult);
        rt::ok!(
            self.generate_call(
                assignment_value.p(),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        (if matches!(expr.op, IncrementDecrementOperator::Increment) {
                            Ptr::new(rt::literal(b"+\0"))
                        } else {
                            Ptr::new(rt::literal(b"-\0"))
                        })
                        .cast(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                Ptr::to(&mut rt::scoped(Arguments::new_copy(args.p())).0),
                Ptr::to(&mut rt::scoped(TypeVector::new()).0),
                false
            )
        );
        let _assignment_value = rt::guard(assignment_value.p());
        rt::ok!(self.generate_assign_to_location(location_ref, assignment_value.p()));
        {
            rt::temp!(t, VisitResult);
            rt::ok!(scope.yield_(ret, {
                t.p().construct_copy(if expr.postfix { current_value } else { assignment_value.p() });
                t.live()
            }));
        }
    }

    pub unsafe fn visit_assignment_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<AssignmentExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(location_ref, LocationReference);
        rt::ok!(self.get_location_reference(location_ref, expr.location));
        let _location_ref = rt::guard(location_ref);
        rt::scoped!(VisitResult, assignment_value = VisitResult::new());
        if expr.op.to_bool() {
            rt::local!(location_value, VisitResult);
            rt::ok!(self.generate_fetch_from_location(location_value, location_ref));
            let _location_value = rt::guard(location_value);
            {
                rt::temp!(t, VisitResult);
                assignment_value.assign_move({
                    rt::ok!(self.visit_expression(t.p(), expr.value));
                    t.live()
                });
            }
            rt::scoped!(Arguments, args = Arguments::new());
            {
                rt::temp!(t, [VisitResult; 2]);
                rt::temp!(t_2, VisitResultVector);
                args.parameters.assign_move({
                    *t_2.p().m() = VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                        ({
                            {
                                let a = t.p().cast::<VisitResult>();
                                a.construct_copy(location_value);

                                a.add(1).construct_copy(assignment_value.p());
                            }
                            t.live()
                        })
                        .raw(),
                    ));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, Arguments);
                rt::temp!(t_3, TypeVector);
                rt::temp!(t_4, VisitResult);
                assignment_value.assign_move({
                    rt::ok!(self.generate_call(
                        t_4.p(),
                        {
                            *t.p().m() = string::new_copy(expr.op.deref_mut());
                            t.live()
                        },
                        {
                            *t_2.p().m() = Arguments::new_copy(args.p());
                            t_2.live()
                        },
                        {
                            *t_3.p().m() = TypeVector::new();
                            t_3.live()
                        },
                        false
                    ));
                    t_4.live()
                });
            }
            rt::ok!(self.generate_assign_to_location(location_ref, assignment_value.p()));
        } else {
            {
                rt::temp!(t, VisitResult);
                assignment_value.assign_move({
                    rt::ok!(self.visit_expression(t.p(), expr.value));
                    t.live()
                });
            }
            rt::ok!(self.generate_assign_to_location(location_ref, assignment_value.p()));
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(scope.yield_(ret, {
                t.p().construct_copy(assignment_value.p());
                t.live()
            }));
        }
    }

    pub unsafe fn visit_floating_point_literal_expression(
        &self,
        ret: Ptr<VisitResult>,
        expr: Ptr<FloatingPointLiteralExpression>,
    ) {
        let result_type: Ptr<Type> = rt::ok!(TypeOracle::get_const_float64_type());
        if GlobalContext::output_rust() {
            {
                rt::temp!(t, string);
                ret.construct(result_type, {
                    RustBorder::literal_f64(t.p(), expr.value);
                    t.live()
                });
            }
            return;
        }
        rt::local!(str_, stringstream);
        str_.construct();
        let _str = rt::guard(str_);
        print___iom_t5(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setprecision(15 + 1))
            .shl_f64(expr.value);
        {
            rt::temp!(t, string);
            ret.construct(result_type, {
                str_.str(t.p());
                t.live()
            });
        }
    }

    pub unsafe fn visit_integer_literal_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<IntegerLiteralExpression>) {
        let result_type: Ptr<Type> = rt::ok!(TypeOracle::get_integer_literal_type());
        if GlobalContext::output_rust() {
            {
                rt::temp!(t, string);
                ret.construct(result_type, {
                    RustBorder::literal(t.p(), expr.value.p());
                    t.live()
                });
            }
            return;
        }
        rt::local!(str_, stringstream);
        str_.construct();
        let _str = rt::guard(str_);
        print_str(
            print_str(
                print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"IntegerLiteral(".p()),
                if expr.value.is_negative() { c"true, 0x".p() } else { c"false, 0x".p() },
            )
            .shl_2(Some(hex_plain))
            .shl_usize(expr.value.absolute_value())
            .shl_2(Some(dec_plain)),
            c"ull)".p(),
        );
        {
            rt::temp!(t, string);
            ret.construct(result_type, {
                str_.str(t.p());
                t.live()
            });
        }
    }

    pub unsafe fn visit_assume_type_impossible_expression(
        &self,
        ret: Ptr<VisitResult>,
        expr: Ptr<AssumeTypeImpossibleExpression>,
    ) {
        rt::ok!(self.visit_expression(ret, expr.expression));
        let _result = rt::guard(ret);
        let result_type: Ptr<Type> =
            rt::ok!(subtract_type(ret.type_(), rt::ok!(TypeVisitor::compute_type(expr.excluded_type))));
        if result_type.is_never() {
            {
                report_error_with_arg::<Ptr<[i8; 17]>, [i8; 17]>(Ptr::new(rt::literal(b"unreachable code\0")));
                return rt::nothing();
            };
        }
        let _cmp: bool = {
            rt::temp!(t, TypeVector);
            rt::temp!(t_2, TypeVector);
            cmp_eq_impl_type_vector(
                {
                    rt::ok!(lower_type(t.p(), result_type));
                    t.live()
                },
                {
                    *t_2.p().m() = TypeVector::from_initializer_list_ptr(initializer_list::of(&[result_type]));
                    t_2.live()
                },
            )
        };
        rt::check!(_cmp, v8_fatal, c"LowerType(result_type) == TypeVector{result_type}");
        rt::ok!(self.assembler().emit(Ptr::to(
            &mut rt::scoped(Instruction::new(Ptr::to(&mut rt::scoped(UnsafeCastInstruction::new(result_type)).0))).0
        )));
        ret.set_type(result_type);
        core::mem::forget(_result);
    }

    pub unsafe fn visit_string_literal_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<StringLiteralExpression>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            ret.construct(rt::ok!(TypeOracle::get_const_string_type()), {
                constexpr_string(t_4.p(), {
                    add_string(
                        t_2.p(),
                        {
                            add_str(t_3.p(), c"\"".p(), {
                                expr.literal.substr(t.p(), 1, expr.literal.size().wrapping_sub(2));
                                t.live()
                            });
                            t_3.live()
                        },
                        c"\"".p(),
                    );
                    t_2.live()
                });
                t_4.live()
            });
        }
    }

    pub unsafe fn get_builtin_code(&self, ret: Ptr<VisitResult>, builtin: Ptr<Builtin>) {
        if builtin.is_external() || !matches!(builtin.kind(), BuiltinKind::Stub) {
            {
                report_error_with_arg::<Ptr<[i8; 83]>, [i8; 83]>(Ptr::new(rt::literal(
                    b"creating function pointers is only allowed for internal builtins with stub linkage\0",
                )));
                return rt::nothing();
            };
        }
        let type_ = rt::ok!(TypeOracle::get_builtin_pointer_type(
            Ptr::to(&mut rt::scoped(TypeVector::new_copy_2(builtin.signature().parameter_types.types.p())).0),
            builtin.signature().return_type
        ))
        .cast::<Type>();
        {
            rt::temp!(t, string);
            rt::temp!(t_2, PushBuiltinPointerInstruction);
            rt::temp!(t_3, Instruction);
            rt::ok!(self.assembler().emit({
                *t_3.p().m() = Instruction::new::<PushBuiltinPointerInstruction>({
                    t_2.p().construct(
                        {
                            *t.p().m() = string::new_copy(builtin.external_name());
                            t.live()
                        },
                        type_,
                    );
                    t_2.live()
                });
                t_3.live()
            }));
        }
        ret.construct_with_stack_range(type_, self.assembler().top_range(1));
    }

    pub unsafe fn visit_location_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<LocationExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        {
            rt::temp!(t, LocationReference);
            rt::temp!(t_2, VisitResult);
            rt::ok!(scope.yield_(ret, {
                rt::ok!(self.generate_fetch_from_location(t_2.p(), {
                    rt::ok!(self.get_location_reference(t.p(), expr.cast()));
                    t.live()
                }));
                t_2.live()
            }));
        }
    }

    pub unsafe fn visit_field_access_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<FieldAccessExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(location, LocationReference);
        rt::ok!(self.get_location_reference_field_access_expression(location, expr));
        let _location = rt::guard(location);
        if location.is_bit_field_access() {
            let identifier: Ptr<IdentifierExpression> = IdentifierExpression::dynamic_cast(expr.object.cast());
            if !identifier.is_null() {
                *self.bitfield_expressions.index_move(Ptr::to(&mut expr.base.base.p())).m() = identifier.name;
            }
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(scope.yield_(ret, {
                rt::ok!(self.generate_fetch_from_location(t.p(), location));
                t.live()
            }));
        }
    }

    pub unsafe fn visit_goto_statement(&self, stmt: Ptr<GotoStatement>) -> Ptr<Type> {
        let label: Ptr<Binding<LocalLabel>> = rt::ok!(self.lookup_label(stmt.label.value.p()));
        let mut parameter_count: usize = label.parameter_types.size();
        if stmt.arguments.size() != parameter_count {
            {
                report_error_i8::<Ptr<usize>, usize, 60, _, 8, usize, 2>(
                    Ptr::new(rt::literal(b"goto to label has incorrect number of parameters (expected \0")),
                    parameter_count.p(),
                    Ptr::new(rt::literal(b" found \0")),
                    Ptr::to(&mut stmt.arguments.size()),
                    Ptr::new(rt::literal(b")\0")),
                );
                return rt::nothing();
            };
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(stmt.label.pos, label.declaration_position());
        }
        if GlobalContext::collect_kythe_data() {
            KytheData::add_binding_use_local_label(stmt.label.pos, label);
        }
        let mut i: usize = 0;
        let arguments: StackRange = self.assembler().top_range(0);
        for e in rt::values(stmt.arguments.begin_mut().__i, stmt.arguments.end_mut().__i) {
            rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
            rt::local!(result, VisitResult);
            rt::ok!(self.visit_expression(result, e));
            let _result = rt::guard(result);
            let parameter_type = *label.parameter_types.index_mut(i);
            i = i.wrapping_add(1);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                result.assign_move({
                    rt::ok!(self.generate_implicit_convert(t_2.p(), parameter_type, {
                        t.p().construct_copy(result);
                        t.live()
                    }));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                arguments.extend(
                    *({
                        rt::ok!(scope.yield_(t_2.p(), {
                            t.p().construct_copy(result);
                            t.live()
                        }));
                        t_2.live()
                    })
                    .stack_range(),
                );
            }
        }
        rt::ok!(self.assembler().goto_with_preserved_slots(label.block, arguments.size()));
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_if_statement(&self, stmt: Ptr<IfStatement>) -> Ptr<Type> {
        let has_else: bool = stmt.if_false.has_value();
        if stmt.is_constexpr {
            rt::local!(expression_result, VisitResult);
            rt::ok!(self.visit_expression(expression_result, stmt.condition));
            let _expression_result = rt::guard(expression_result);
            if expression_result.type_() != rt::ok!(TypeOracle::get_constexpr_bool_type()) {
                rt::local!(stream, stringstream);
                stream.construct();
                let _stream = rt::guard(stream);
                rt::ok!(print_type(
                    print_str(
                        print_str(
                            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"expression should return type constexpr bool ".p()
                        ),
                        c"but returns type ".p()
                    ),
                    expression_result.type_()
                ));
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            stream.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            let true_block: Ptr<Block> = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0,
                ),
                false,
            );
            let false_block: Ptr<Block> = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0,
                ),
                false,
            );
            let mut done_block: Ptr<Block> = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0,
                ),
                false,
            );
            rt::ok!(
                self.assembler().emit(Ptr::to(
                    &mut rt::scoped(Instruction::new(Ptr::to(
                        &mut rt::scoped(ConstexprBranchInstruction::new(
                            Ptr::to(&mut rt::scoped(string::new_copy(expression_result.constexpr_value())).0),
                            true_block,
                            false_block
                        ))
                        .0
                    )))
                    .0
                ))
            );
            self.assembler().bind(true_block);
            let left_result: Ptr<Type> = rt::ok!(self.visit_statement(stmt.if_true));
            if left_result == rt::ok!(TypeOracle::get_void_type()) {
                rt::ok!(self.assembler().goto(done_block));
            }
            self.assembler().bind(false_block);
            let mut right_result: Ptr<Type> = rt::ok!(TypeOracle::get_void_type());
            if has_else {
                right_result = rt::ok!(self.visit_statement(*stmt.if_false.deref_mut()));
            }
            if right_result == rt::ok!(TypeOracle::get_void_type()) {
                rt::ok!(self.assembler().goto(done_block));
            }
            if left_result.is_never() != right_result.is_never() {
                rt::local!(stream, stringstream);
                stream.construct();
                let _stream = rt::guard(stream);
                {
                    rt::temp!(t, string);
                    print_string(
                        print_str(
                            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"either both or neither branches in a constexpr if statement must reach their end at".p(),
                        ),
                        {
                            position_as_string(t.p(), stmt.pos);
                            t.live()
                        },
                    );
                }
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            stream.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            if left_result != rt::ok!(TypeOracle::get_never_type()) {
                self.assembler().bind(done_block);
            }
            left_result
        } else {
            let true_block: Ptr<Block> = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                        self.assembler().current_stack(),
                    ))
                    .0,
                ),
                is_deferred(stmt.if_true),
            );
            let false_block: Ptr<Block> = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                        self.assembler().current_stack(),
                    ))
                    .0,
                ),
                stmt.if_false.to_bool() && is_deferred(*stmt.if_false.deref_mut()),
            );
            rt::ok!(self.generate_expression_branch(stmt.condition, true_block, false_block));
            let mut live = false;
            let done_block: Ptr<Block>;
            if has_else {
                done_block = self.assembler().new_block(
                    Ptr::to(
                        &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT))
                            .0,
                    ),
                    false,
                );
            } else {
                done_block = false_block;
                live = true;
            }
            self.assembler().bind(true_block);
            let result: Ptr<Type> = rt::ok!(self.visit_statement(stmt.if_true));
            if result == rt::ok!(TypeOracle::get_void_type()) {
                live = true;
                rt::ok!(self.assembler().goto(done_block));
            }
            if has_else {
                self.assembler().bind(false_block);
                let result: Ptr<Type> = rt::ok!(self.visit_statement(*stmt.if_false.deref_mut()));
                if result == rt::ok!(TypeOracle::get_void_type()) {
                    live = true;
                    rt::ok!(self.assembler().goto(done_block));
                }
            }
            if live {
                self.assembler().bind(done_block);
            }
            if live { rt::ok!(TypeOracle::get_void_type()) } else { rt::ok!(TypeOracle::get_never_type()) }
        }
    }

    pub unsafe fn visit_while_statement(&self, stmt: Ptr<WhileStatement>) -> Ptr<Type> {
        let body_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            false,
        );
        let exit_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            false,
        );
        let header_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        rt::ok!(self.assembler().goto(header_block));
        self.assembler().bind(header_block);
        rt::ok!(self.generate_expression_branch(stmt.condition, body_block, exit_block));
        self.assembler().bind(body_block);
        {
            rt::local!(activator, BreakContinueActivator);
            activator.construct(exit_block, header_block);
            let _activator = rt::guard(activator);
            let body_result: Ptr<Type> = rt::ok!(self.visit_statement(stmt.body));
            if body_result != rt::ok!(TypeOracle::get_never_type()) {
                rt::ok!(self.assembler().goto(header_block));
            }
        }
        self.assembler().bind(exit_block);
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_block_statement(&self, block: Ptr<BlockStatement>) -> Ptr<Type> {
        rt::scoped!(
            BlockBindings<LocalValue>,
            block_bindings = BlockBindings::<LocalValue>::new(ContextualVariable::<
                ValueBindingsManager,
                BindingsManager<LocalValue>,
            >::get())
        );
        let mut type_: Ptr<Type> = rt::ok!(TypeOracle::get_void_type());
        for s in rt::values(block.statements.begin_mut().__i, block.statements.end_mut().__i) {
            rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            source_position.construct(s.pos.p());
            let _source_position = rt::guard(source_position);
            if type_.is_never() {
                {
                    report_error_with_arg::<Ptr<[i8; 40]>, [i8; 40]>(Ptr::new(rt::literal(
                        b"statement after non-returning statement\0",
                    )));
                    return rt::nothing();
                };
            }
            let var_declaration: Ptr<VarDeclarationStatement> = VarDeclarationStatement::dynamic_cast(s.cast());
            if !var_declaration.is_null() {
                type_ = rt::ok!(
                    self.visit_var_declaration_statement_with_block_bindings(var_declaration, block_bindings.p())
                );
            } else {
                type_ = rt::ok!(self.visit_statement(s));
            }
        }
        type_
    }

    pub unsafe fn visit_debug_statement(&self, stmt: Ptr<DebugStatement>) -> Ptr<Type> {
        rt::scoped!(string, reason = string::new());
        let mut kind = AbortInstructionKind::DebugBreak;
        let return_type: Ptr<Type>;
        match stmt.kind {
            DebugStatementKind::Unreachable => {
                // Use the same string as in C++ to simplify fuzzer pattern-matching.
                reason.assign_str_2(*UNREACHABLE_CODE_MESSAGE.p());
                return_type = rt::ok!(TypeOracle::get_never_type());
                kind = AbortInstructionKind::Unreachable;
            }
            DebugStatementKind::Debug => {
                reason.assign_str_2(c"debug break".p());
                return_type = rt::ok!(TypeOracle::get_void_type());
                kind = AbortInstructionKind::DebugBreak;
            }
        }
        rt::ok!(
            self.assembler().emit(Ptr::to(
                &mut rt::scoped(Instruction::new(Ptr::to(
                    &mut rt::scoped(AbortInstruction::new(
                        kind,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                Ptr::new(rt::EMPTY.as_ptr()),
                                rt::zeroed!(allocator<i8>)
                            ))
                            .0
                        )
                    ))
                    .0
                )))
                .0
            ))
        );
        return_type
    }
}

pub unsafe fn format_assert_source(ret: Ptr<string>, str_: Ptr<string>) {
    // Replace all whitespace characters with a space character.
    rt::scoped!(string, str_no_newlines = string::new_copy(str_));
    replace_if(
        str_no_newlines.begin_mut(),
        str_no_newlines.end_mut(),
        FormatAssertSourceClosure_2 { _empty: 0 },
        Ptr::to(&mut (b' ' as i8)),
    );
    // str might include indentation, squash multiple space characters into one.
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    unique_copy(
        str_no_newlines.begin_mut(),
        str_no_newlines.end_mut(),
        back_inserter(ret),
        FormatAssertSourceClosure { _empty: 0 },
    );
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatAssertSourceClosure_2 {
    pub _empty: u8,
}

impl FormatAssertSourceClosure_2 {
    #[inline]
    pub unsafe fn call(&self, c: u8) -> i32 { isspace(c as i32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatAssertSourceClosure {
    pub _empty: u8,
}

impl FormatAssertSourceClosure {
    #[inline]
    pub unsafe fn call(&self, a: i8, b: i8) -> bool { a as u8 == b' ' && b as u8 == b' ' }
}

impl ImplementationVisitor {
    pub unsafe fn visit_assert_statement(&self, stmt: Ptr<AssertStatement>) -> Ptr<Type> {
        if matches!(stmt.kind, AssertKind::StaticAssert) {
            let mut message = rt::room!(string);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add_string_string(
                    message.p(),
                    {
                        add_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"static_assert(".p(), stmt.source.p());
                                t.live()
                            },
                            c") at ".p(),
                        );
                        t_2.live()
                    },
                    {
                        to_string_source_position(t_3.p(), stmt.pos.p());
                        t_3.live()
                    },
                );
            }
            let _message = rt::guard(message.p());
            {
                rt::temp!(t, [string; 2]);
                rt::temp!(t_2, vector<string, allocator<string>>);
                rt::temp!(t_3, string);
                rt::temp!(t_6, QualifiedName);
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
                rt::temp!(t_5, [VisitResult; 2]);
                rt::temp!(t_9, Arguments);
                rt::temp!(t_10, TypeVector);
                rt::temp!(t_4, VisitResult);
                rt::ok!(self.generate_call_qualified_name(
                    t_4.p(),
                    {
                        *t_6.p().m() = QualifiedName::with_namespace_qualification(
                            {
                                *t_2.p().m() =
                                    vector::from_initializer_list_initializer_list_2(initializer_list::<string>::of(
                                        ({
                                            *t.p().m() = [
                                                string::with_value(
                                                    Ptr::new(rt::EMPTY.as_ptr()),
                                                    rt::zeroed!(allocator<i8>),
                                                ),
                                                string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                ),
                                            ];
                                            t.live()
                                        })
                                        .raw(),
                                    ));
                                t_2.live()
                            },
                            {
                                *t_3.p().m() =
                                    string::with_value(*STATIC_ASSERT_MACRO_STRING.p(), rt::zeroed!(allocator<i8>));
                                t_3.live()
                            },
                        );
                        t_6.live()
                    },
                    {
                        *t_9.p().m() = Arguments {
                            parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                ({
                                    {
                                        let a = t_5.p().cast::<VisitResult>();
                                        rt::ok!(self.visit_expression(a, stmt.expression));
                                        let _part = rt::part(a);
                                        a.add(1).construct(rt::ok!(TypeOracle::get_constexpr_string_type()), {
                                            constexpr_string(t_7.p(), {
                                                string_literal_quote(t_8.p(), message.p());
                                                t_8.live()
                                            });
                                            t_7.live()
                                        });
                                    }
                                    t_5.live()
                                })
                                .raw(),
                            )),
                            labels: VectorLocalLabel::new(),
                        };
                        t_9.live()
                    },
                    {
                        *t_10.p().m() = TypeVector::new();
                        t_10.live()
                    },
                    false
                ));
                t_4.live();
            }
            return rt::ok!(TypeOracle::get_void_type());
        }
        // When the sandbox is off, sbxchecks become dchecks.
        // DCHECK_IMPLIES(stmt->kind == AssertStatement::AssertKind::SbxCheck, V8_ENABLE_SANDBOX_BOOL);
        let do_check = !matches!(stmt.kind, AssertKind::Dcheck) || GlobalContext::force_assert_statements();
        let mut resume_block = Ptr::<Block>::null();
        if !do_check {
            let unreachable_block: Ptr<Block> = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                        self.assembler().current_stack(),
                    ))
                    .0,
                ),
                false,
            );
            resume_block = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                        self.assembler().current_stack(),
                    ))
                    .0,
                ),
                false,
            );
            rt::ok!(self.assembler().goto(resume_block));
            self.assembler().bind(unreachable_block);
        }
        // CSA_DCHECK & co. are not used here on purpose for two reasons. First,
        // Torque allows and handles two types of expressions in the if protocol
        // automagically, ones that return TNode<BoolT> and those that use the
        // BranchIf(..., Label* true, Label* false) idiom. Because the machinery to
        // handle this is embedded in the expression handling and to it's not
        // possible to make the decision to use CSA_DCHECK or CSA_DCHECK_BRANCH
        // isn't trivial up-front. Secondly, on failure, the assert text should be
        // the corresponding Torque code, not the -gen.cc code, which would be the
        // case when using CSA_DCHECK_XXX.
        let true_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            false,
        );
        let false_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            true,
        );
        rt::ok!(self.generate_expression_branch(stmt.expression, true_block, false_block));
        self.assembler().bind(false_block);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, AbortInstruction);
            rt::temp!(t_5, Instruction);
            rt::ok!(self.assembler().emit({
                *t_5.p().m() = Instruction::new::<AbortInstruction>({
                    *t_4.p().m() = AbortInstruction::new(AbortInstructionKind::AssertionFailure, {
                        add_string(
                            t_3.p(),
                            {
                                add_str(t_2.p(), c"Torque assert '".p(), {
                                    format_assert_source(t.p(), stmt.source.p());
                                    t.live()
                                });
                                t_2.live()
                            },
                            c"' failed".p(),
                        );
                        t_3.live()
                    });
                    t_4.live()
                });
                t_5.live()
            }));
        }
        self.assembler().bind(true_block);
        if !do_check {
            self.assembler().bind(resume_block);
        }
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_expression_statement(&self, stmt: Ptr<ExpressionStatement>) -> Ptr<Type> {
        let type_: Ptr<Type> = {
            rt::temp!(t, VisitResult);
            ({
                rt::ok!(self.visit_expression(t.p(), stmt.expression));
                t.live()
            })
            .type_()
        };
        if type_.is_never() { type_ } else { rt::ok!(TypeOracle::get_void_type()) }
    }

    pub unsafe fn visit_return_statement(&self, stmt: Ptr<ReturnStatement>) -> Ptr<Type> {
        let current_callable = *ContextualVariable::<CurrentCallable, Ptr<Callable>>::get();
        if current_callable.signature().return_type.is_never() {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            print_str(
                s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"cannot return from a function with return type never".p(),
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let end: Ptr<LocalLabel> = {
            rt::temp!(t, string);
            (if current_callable.is_macro() {
                rt::ok!(self.lookup_label({
                    *t.p().m() = string::with_value(*MACRO_END_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                    t.live()
                }))
            } else {
                Ptr::<Binding<LocalLabel>>::null()
            })
            .cast()
        };
        if current_callable.has_return_value() {
            if !stmt.value.to_bool() {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                rt::ok!(print_type(
                    print_str(
                        s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"return expression needs to be specified for a return type of ".p()
                    ),
                    current_callable.signature().return_type
                ));
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            s.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::local!(expression_result, VisitResult);
            rt::ok!(self.visit_expression(expression_result, *stmt.value.deref_mut()));
            let _expression_result = rt::guard(expression_result);
            rt::local!(return_result, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(self.generate_implicit_convert(return_result, current_callable.signature().return_type, {
                    t.p().construct_copy(expression_result);
                    t.live()
                }));
            }
            let _return_result = rt::guard(return_result);
            if current_callable.is_macro() {
                if return_result.is_on_stack() {
                    let return_value_range: StackRange =
                        rt::ok!(self.generate_label_goto(end, optional_3::from_value_2(*return_result.stack_range())));
                    {
                        rt::temp!(t, VisitResult);
                        self.set_return_value({
                            t.p().construct_with_stack_range(return_result.type_(), return_value_range);
                            t.live()
                        });
                    }
                } else {
                    rt::ok!(self.generate_label_goto(end, optional_3::new()));
                    {
                        rt::temp!(t, VisitResult);
                        self.set_return_value({
                            t.p().construct_copy(return_result);
                            t.live()
                        });
                    }
                }
            } else if current_callable.is_builtin() {
                rt::ok!(
                    self.assembler().emit(Ptr::to(
                        &mut rt::scoped(Instruction::new(Ptr::to(
                            &mut rt::scoped(ReturnInstruction::new(rt::ok!(lowered_slot_count(
                                current_callable.signature().return_type
                            ))))
                            .0
                        )))
                        .0
                    ))
                );
            } else {
                unreachable!();
            }
        } else {
            if stmt.value.to_bool() {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                print_str(
                    s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"return expression can't be specified for a void or never return type".p(),
                );
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            s.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::ok!(self.generate_label_goto(end, optional_3::new()));
        }
        current_callable.increment_returns();
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_try_label_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<TryLabelExpression>) {
        let parameter_count: usize = expr.label_block.parameters.names.size();
        rt::scoped!(vector<VisitResult, allocator<VisitResult>>, parameters = vector::<VisitResult, allocator<VisitResult>>::new());
        let done_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        *ret.m() = VisitResult::new();
        let _try_result = rt::guard(ret);
        let label_block: Ptr<Block>;
        {
            rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            source_position.construct(expr.label_block.pos.p());
            let _source_position = rt::guard(source_position);
            if expr.label_block.parameters.has_varargs {
                {
                    report_error_with_arg::<Ptr<[i8; 36]>, [i8; 36]>(Ptr::new(rt::literal(
                        b"cannot use ... for label parameters\0",
                    )));
                    return rt::nothing();
                };
            }
            rt::scoped!(
                Stack<Ptr<Type>>,
                label_input_stack = Stack::<Ptr<Type>>::new_copy(self.assembler().current_stack())
            );
            rt::scoped!(TypeVector, parameter_types = TypeVector::new());
            for i in 0..parameter_count {
                let type_: Ptr<Type> =
                    rt::ok!(TypeVisitor::compute_type(*expr.label_block.parameters.types.index_mut(i)));
                parameter_types.push_back_copy_4(type_);
                if type_.dyn_is_constexpr() {
                    {
                        report_error_with_arg::<Ptr<[i8; 46]>, [i8; 46]>(Ptr::new(rt::literal(
                            b"no constexpr type allowed for label arguments\0",
                        )));
                        return rt::nothing();
                    };
                }
                let range: StackRange = {
                    rt::temp!(t, TypeVector);
                    label_input_stack.push_many({
                        rt::ok!(lower_type(t.p(), type_));
                        t.live()
                    })
                };
                {
                    rt::temp!(t, VisitResult);
                    parameters.push_back_move_5({
                        t.p().construct_with_stack_range(type_, range);
                        t.live()
                    });
                }
            }
            label_block = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                        label_input_stack.p(),
                    ))
                    .0,
                ),
                is_deferred(expr.label_block.body),
            );
            rt::local!(label_binding, Binding<LocalLabel>);
            label_binding.construct_identifier(
                ContextualVariable::<LabelBindingsManager, BindingsManager<LocalLabel>>::get(),
                expr.label_block.label,
                Ptr::to(
                    &mut rt::scoped(LocalLabel::new(
                        label_block,
                        Ptr::to(&mut rt::scoped(TypeVector::new_move(parameter_types.p())).0),
                    ))
                    .0,
                ),
            );
            let _label_binding = rt::guard(label_binding);
            // Visit try
            rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(self.p()));
            {
                rt::temp!(t, VisitResult);
                ret.assign_move({
                    rt::ok!(self.visit_expression(t.p(), expr.try_expression));
                    t.live()
                });
            }
            if ret.type_() != rt::ok!(TypeOracle::get_never_type()) {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    ret.assign_move({
                        rt::ok!(stack_scope.yield_(t_2.p(), {
                            t.p().construct_copy(ret);
                            t.live()
                        }));
                        t_2.live()
                    });
                }
                rt::ok!(self.assembler().goto(done_block));
            }
        }
        // Visit and output the code for the label block. If the label block falls
        // through, then the try must not return a value. Also, if the try doesn't
        // fall through, but the label does, then overall the try-label block
        // returns type void.
        self.assembler().bind(label_block);
        let label_result: Ptr<Type> = {
            rt::scoped!(
                BlockBindings<LocalValue>,
                parameter_bindings = BlockBindings::<LocalValue>::new(ContextualVariable::<
                    ValueBindingsManager,
                    BindingsManager<LocalValue>,
                >::get())
            );
            for i in 0..parameter_count {
                let name = *expr.label_block.parameters.names.index_mut(i);
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, LocationReference);
                    rt::temp!(t_4, LocalValue);
                    rt::ok!(parameter_bindings.add_identifier(
                        name,
                        {
                            t_4.p().construct({
                                LocationReference::temporary_with_temporary(
                                    t_3.p(),
                                    {
                                        t.p().construct_copy(parameters.index_mut(i));
                                        t.live()
                                    },
                                    {
                                        add_str_copy(t_2.p(), c"parameter ".p(), name.value.p());
                                        t_2.live()
                                    },
                                );
                                t_3.live()
                            });
                            t_4.live()
                        },
                        false
                    ));
                }
            }
            rt::ok!(self.visit_statement(expr.label_block.body))
        };
        if !ret.type_().is_void_or_never() && label_result.is_void() {
            {
                report_error_with_arg::<Ptr<[i8; 63]>, [i8; 63]>(Ptr::new(rt::literal(
                    b"otherwise clauses cannot fall through in a non-void expression\0",
                )));
                return rt::nothing();
            };
        }
        if label_result != rt::ok!(TypeOracle::get_never_type()) {
            rt::ok!(self.assembler().goto(done_block));
        }
        if label_result.is_void() && ret.type_().is_never() {
            {
                rt::temp!(t, VisitResult);
                ret.assign_move({
                    t.p().construct_with_stack_range(rt::ok!(TypeOracle::get_void_type()), *ret.stack_range());
                    t.live()
                });
            }
        }
        if !ret.type_().is_never() {
            self.assembler().bind(done_block);
        }
        core::mem::forget(_try_result);
    }

    pub unsafe fn visit_statement_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<StatementExpression>) {
        ret.construct_with_stack_range(rt::ok!(self.visit_statement(expr.statement)), self.assembler().top_range(0));
    }

    pub unsafe fn visit_initializer_results(
        &self,
        ret: Ptr<InitializerResults>,
        class_type: Ptr<ClassType>,
        initializers: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        for initializer in rt::each(initializers.begin().__i, initializers.end().__i) {
            ret.names.push_back_copy_4(initializer.name);
            let mut e = initializer.expression;
            let field: Ptr<Field> = rt::ok!(class_type.lookup_field(initializer.name.value.p()));
            let has_index: bool = field.index.base.has_value_2();
            let s: Ptr<SpreadExpression> = SpreadExpression::dynamic_cast(e.cast());
            if !s.is_null() {
                if !has_index {
                    {
                        report_error::<Ptr<string>, 74, _, 10>(
                            Ptr::new(rt::literal(
                                b"spread expressions can only be used to initialize indexed class fields ('\0",
                            )),
                            initializer.name.value.p(),
                            Ptr::new(rt::literal(b"' is not)\0")),
                        );
                        return rt::nothing();
                    };
                }
                e = s.spreadee;
            } else if has_index {
                {
                    report_error::<Ptr<string>, 26, _, 45>(
                        Ptr::new(rt::literal(b"the indexed class field '\0")),
                        initializer.name.value.p(),
                        Ptr::new(rt::literal(b"' must be initialized with a spread operator\0")),
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, VisitResult);
                rt::ok!(self.visit_expression(t.p(), e));
                let a = t.live();
                ret.field_value_map.index_copy_string(field.name_and_type.name.p()).assign_move(a);
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn generate_field_reference(
        &self,
        ret: Ptr<LocationReference>,
        object: Ptr<VisitResult>,
        field: Ptr<Field>,
        class_type: Ptr<ClassType>,
        treat_optional_as_indexed: bool,
    ) {
        if field.index.base.has_value_2() {
            rt::local!(slice, LocationReference);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, [VisitResult; 1]);
                rt::temp!(t_3, Arguments);
                rt::temp!(t_4, TypeVector);
                rt::temp!(t_5, VisitResult);
                LocationReference::heap_slice_with_heap_slice(slice, {
                    rt::ok!(self.generate_call(
                        t_5.p(),
                        {
                            class_type.get_slice_macro_name(t.p(), field);
                            t.live()
                        },
                        {
                            *t_3.p().m() = Arguments {
                                parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                    ({
                                        let a = t_2.p().cast::<VisitResult>();
                                        a.construct_copy(object);
                                        t_2.live()
                                    })
                                    .raw(),
                                )),
                                labels: VectorLocalLabel::new(),
                            };
                            t_3.live()
                        },
                        {
                            *t_4.p().m() = TypeVector::new();
                            t_4.live()
                        },
                        false
                    ));
                    t_5.live()
                });
            }
            let _slice = rt::guard(slice);
            if field.index.arrow().optional && !treat_optional_as_indexed {
                // This field was declared using optional syntax, so any reference to it
                // is implicitly a reference to the first item.
                {
                    rt::temp!(t, LocationReference);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, VisitResult);
                    rt::ok!(self.generate_reference_to_item_in_heap_slice(
                        ret,
                        {
                            t.p().construct_copy(slice);
                            t.live()
                        },
                        {
                            t_3.p().construct(rt::ok!(TypeOracle::get_const_int31_type()), {
                                *t_2.p().m() = string::with_value(c"0".p(), rt::zeroed!(allocator<i8>));
                                t_2.live()
                            });
                            t_3.live()
                        }
                    ));
                }
                return;
            } else {
                ret.construct_move(slice);
                return;
            }
        }
        // DCHECK(field.offset.has_value());
        let result_range: StackRange = self.assembler().top_range(0);
        {
            rt::temp!(t, VisitResult);
            result_range.extend(
                *({
                    rt::ok!(self.generate_copy(t.p(), object));
                    t.live()
                })
                .stack_range(),
            );
        }
        rt::local!(offset, VisitResult);
        {
            rt::temp!(t, string);
            offset.construct(rt::ok!(TypeOracle::get_const_int31_type()), {
                utils::to_string(t.p(), field.offset.deref());
                t.live()
            });
        }
        let _offset = rt::guard(offset);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            offset.assign_move({
                rt::ok!(self.generate_implicit_convert(t_2.p(), rt::ok!(TypeOracle::get_int_ptr_type()), {
                    t.p().construct_copy(offset);
                    t.live()
                }));
                t_2.live()
            });
        }
        result_range.extend(*offset.stack_range());
        let type_: Ptr<Type> =
            rt::ok!(TypeOracle::get_reference_type(field.name_and_type.type_, field.const_qualified));
        {
            rt::temp!(t, VisitResult);
            LocationReference::heap_reference_with_heap_reference(
                ret,
                {
                    t.p().construct_with_stack_range(type_, result_range);
                    t.live()
                },
                field.synchronization,
            );
        }
    }

    /// This is used to generate field references during initialization, where we can
    /// reuse the offsets used for computing the allocation size.
    pub unsafe fn generate_field_reference_for_init(
        &self,
        ret: Ptr<LocationReference>,
        object: Ptr<VisitResult>,
        field: Ptr<Field>,
        layout: Ptr<LayoutForInitialization>,
    ) {
        let result_range: StackRange = self.assembler().top_range(0);
        {
            rt::temp!(t, VisitResult);
            result_range.extend(
                *({
                    rt::ok!(self.generate_copy(t.p(), object));
                    t.live()
                })
                .stack_range(),
            );
        }
        rt::local!(offset, VisitResult);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(self.generate_implicit_convert(offset, rt::ok!(TypeOracle::get_int_ptr_type()), {
                t.p().construct_copy(layout.offsets.at_string_string(field.name_and_type.name.p()));
                t.live()
            }));
        }
        let _offset = rt::guard(offset);
        result_range.extend(*offset.stack_range());
        if field.index.to_bool_2() {
            rt::local!(length, VisitResult);
            rt::ok!(self.generate_copy(length, layout.array_lengths.at_string_string(field.name_and_type.name.p())));
            let _length = rt::guard(length);
            result_range.extend(*length.stack_range());
            let slice_type: Ptr<Type> = rt::ok!(TypeOracle::get_mutable_slice_type(field.name_and_type.type_));
            {
                rt::temp!(t, VisitResult);
                LocationReference::heap_slice_with_heap_slice(ret, {
                    t.p().construct_with_stack_range(slice_type, result_range);
                    t.live()
                });
            }
        } else {
            // Const fields are writable during initialization.
            rt::local!(heap_reference, VisitResult);
            heap_reference.construct_with_stack_range(
                rt::ok!(TypeOracle::get_mutable_reference_type(field.name_and_type.type_)),
                result_range,
            );
            let _heap_reference = rt::guard(heap_reference);
            {
                rt::temp!(t, VisitResult);
                LocationReference::heap_reference_with_heap_reference(
                    ret,
                    {
                        t.p().construct_copy(heap_reference);
                        t.live()
                    },
                    FieldSynchronization::None,
                );
            }
        }
    }

    pub unsafe fn initialize_class(
        &self,
        class_type: Ptr<ClassType>,
        allocate_result: Ptr<VisitResult>,
        initializer_results: Ptr<InitializerResults>,
        layout: Ptr<LayoutForInitialization>,
    ) {
        let super_: Ptr<ClassType> = class_type.get_super_class();
        if !super_.is_null() {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(self.initialize_class(
                    super_,
                    {
                        t.p().construct_copy(allocate_result);
                        t.live()
                    },
                    initializer_results,
                    layout
                ));
            }
        }
        let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!(class_type.fields());
        for f in rt::each(range.begin().__i, range.end().__i) {
            // Support optional padding fields.
            if f.name_and_type.type_.is_void() {
                continue;
            }
            rt::local!(initializer_value, VisitResult);
            initializer_value
                .construct_copy(initializer_results.field_value_map.at_string_string(f.name_and_type.name.p()));
            let _initializer_value = rt::guard(initializer_value);
            rt::local!(field, LocationReference);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(self.generate_field_reference_for_init(
                    field,
                    {
                        t.p().construct_copy(allocate_result);
                        t.live()
                    },
                    f,
                    layout
                ));
            }
            let _field = rt::guard(field);
            if f.index.to_bool_2() {
                rt::dcheck!(field.is_heap_slice());
                rt::local!(slice, VisitResult);
                slice.construct_copy(field.get_visit_result());
                let _slice = rt::guard(slice);
                {
                    rt::temp!(t, [string; 1]);
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, QualifiedName);
                    rt::temp!(t_4, [VisitResult; 2]);
                    rt::temp!(t_7, Arguments);
                    rt::temp!(t_8, TypeVector);
                    rt::temp!(t_3, VisitResult);
                    rt::ok!(self.generate_call_qualified_name(
                        t_3.p(),
                        {
                            *t_6.p().m() = QualifiedName::with_namespace_qualification(
                                {
                                    *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            ({
                                                *t.p().m() = [string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                )];
                                                t.live()
                                            })
                                            .raw(),
                                        ),
                                    );
                                    t_2.live()
                                },
                                {
                                    *t_5.p().m() = string::with_value(
                                        c"InitializeFieldsFromIterator".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                            );
                            t_6.live()
                        },
                        {
                            *t_7.p().m() = Arguments {
                                parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                    ({
                                        {
                                            let a = t_4.p().cast::<VisitResult>();
                                            a.construct_copy(slice);

                                            a.add(1).construct_copy(initializer_value);
                                        }
                                        t_4.live()
                                    })
                                    .raw(),
                                )),
                                labels: VectorLocalLabel::new(),
                            };
                            t_7.live()
                        },
                        {
                            *t_8.p().m() = TypeVector::new();
                            t_8.live()
                        },
                        false
                    ));
                    t_3.live();
                }
            } else {
                rt::ok!(self.generate_assign_to_location(field, initializer_value));
            }
        }
    }

    pub unsafe fn generate_array_length_expression(
        &self,
        ret: Ptr<VisitResult>,
        array_length: Ptr<Expression>,
        nspace: Ptr<Namespace>,
        bindings: Ptr<MapLocalValue>,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        pos_scope.construct(array_length.pos.p());
        let _pos_scope = rt::guard(pos_scope);
        // Switch to the namespace where the class was declared.
        rt::local!(current_scope_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_scope_scope.construct(nspace);
        let _current_scope_scope = rt::guard(current_scope_scope);
        // Reset local bindings and install local binding for the preceding fields.
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        bindings_managers_scope.construct();
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::scoped!(
            BlockBindings<LocalValue>,
            field_bindings = BlockBindings::<LocalValue>::new(ContextualVariable::<
                ValueBindingsManager,
                BindingsManager<LocalValue>,
            >::get())
        );
        let begin: MapConstIteratorLocalValue = bindings.begin();
        let end: MapConstIteratorLocalValue = bindings.end();
        while map::ne_tree_const_iterator(begin, end) {
            let p: Ptr<pair<string, LocalValue>> = begin.deref();
            {
                rt::temp!(t, string);
                rt::temp!(t_2, LocalValue);
                rt::ok!(field_bindings.add(
                    {
                        *t.p().m() = string::new_copy(p.first.p());
                        t.live()
                    },
                    {
                        t_2.p().construct_copy(p.second.p());
                        t_2.live()
                    },
                    true
                ));
            }
            begin.inc();
        }
        rt::local!(length, VisitResult);
        rt::ok!(self.visit_expression(length, array_length));
        let _length = rt::guard(length);
        let mut converted_length = rt::room!(VisitResult);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, [VisitResult; 1]);
            rt::temp!(t_3, Arguments);
            rt::temp!(t_4, TypeVector);
            rt::ok!(self.generate_call(
                converted_length.p(),
                {
                    *t.p().m() = string::with_value(c"Convert".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    *t_3.p().m() = Arguments {
                        parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                            ({
                                let a = t_2.p().cast::<VisitResult>();
                                a.construct_copy(length);
                                t_2.live()
                            })
                            .raw(),
                        )),
                        labels: VectorLocalLabel::new(),
                    };
                    t_3.live()
                },
                {
                    *t_4.p().m() = TypeVector::from_initializer_list_ptr(initializer_list::<Ptr<Type>>::of(&[
                        rt::ok!(TypeOracle::get_int_ptr_type()),
                        length.type_(),
                    ]));
                    t_4.live()
                },
                false
            ));
        }
        let _converted_length = rt::guard(converted_length.p());
        {
            rt::temp!(t, VisitResult);
            rt::ok!(stack_scope.yield_(ret, {
                t.p().construct_copy(converted_length.p());
                t.live()
            }));
        }
    }

    pub unsafe fn generate_array_length(&self, ret: Ptr<VisitResult>, object: Ptr<VisitResult>, field: Ptr<Field>) {
        // DCHECK(field.index);
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(self.p()));
        let class_type = *(*Ptr::to(&mut object.type_().class_supertype())).deref_move();
        rt::local!(bindings, MapLocalValue);
        bindings.construct();
        let _bindings = rt::guard(bindings);
        let mut before_current = true;
        {
            rt::local!(range, vector<Field, allocator<Field>>);
            rt::ok!(class_type.compute_all_fields(range));
            let _range = rt::guard(range);
            for f in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if eq(field.name_and_type.name.p(), f.name_and_type.name.p()) {
                    before_current = false;
                }
                // We can't generate field references eagerly here, because some preceding
                // fields might be optional, and attempting to get a reference to an
                // optional field can crash the program if the field isn't present.
                // Instead, we use the lazy form of LocalValue to only generate field
                // references if they are used in the length expression.
                {
                    rt::temp!(t, GenerateArrayLengthClosure);
                    rt::temp!(t_3, function<*mut LocationReference>);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_2, LocalValue);
                    rt::temp!(t_6, pair<string, LocalValue>);
                    bindings.insert_string_pair({
                        t_6.p().construct_with_u1(f.name_and_type.name.p(), {
                            if f.const_qualified {
                                if before_current {
                                    t_2.p().construct_from_fn({
                                        t_3.p()
                                            .construct_2::<GenerateArrayLengthClosure, Ptr<GenerateArrayLengthClosure>>(
                                                {
                                                    {
                                                        let v = t.p();
                                                        v.m().this_ = self.p();
                                                        v.object.construct_copy(object);

                                                        v.m().f = Field::new_copy(f);
                                                        v.m().class_type = class_type;
                                                    }
                                                    t.live()
                                                },
                                            );
                                        t_3.live()
                                    });
                                } else {
                                    t_2.p().construct_from_string({
                                        *t_4.p().m() = string::with_value(
                                            c"Array lengths may only refer to fields defined earlier".p(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_4.live()
                                    });
                                }
                            } else {
                                t_2.p().construct_from_string({
                                    *t_5.p().m() = string::with_value(
                                        c"Non-const fields cannot be used for array lengths.".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                });
                            }
                            t_2.live()
                        });
                        t_6.live()
                    });
                }
            }
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(stack_scope.yield_(ret, {
                rt::ok!(self.generate_array_length_expression(
                    t.p(),
                    field.index.arrow().expr,
                    class_type.nspace(),
                    bindings
                ));
                t.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateArrayLengthClosure {
    pub this_: Ptr<ImplementationVisitor>,
    pub object: VisitResult,
    pub f: Field,
    pub class_type: Ptr<ClassType>,
}

impl GenerateArrayLengthClosure {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().this_ = other.this_;
        self.object.construct_copy(other.object.p());
        self.m().f = Field::new_copy(other.f.p());
        self.m().class_type = other.class_type;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().this_ = other.this_;
        self.object.construct_move(other.object.p());
        self.m().f = Field::new_copy(other.f.p());
        self.m().class_type = other.class_type;
    }

    #[inline]
    pub unsafe fn call(&self, ret: Ptr<LocationReference>) {
        {
            rt::temp!(t, VisitResult);
            rt::ok!(self.this_.generate_field_reference(
                ret,
                {
                    t.p().construct_copy(self.object.p());
                    t.live()
                },
                self.f.p(),
                self.class_type,
                false
            ));
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.f.destroy();
        self.object.destroy();
    }
}

impl rt::Destroy for GenerateArrayLengthClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenerateArrayLengthClosure) { GenerateArrayLengthClosure::destroy(&*this) }
}

pub static GENERATE_ARRAY_LENGTH_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(
    c"ZN2v88internal6torque21ImplementationVisitor19GenerateArrayLengthENS1_11VisitResultERKNS1_5FieldEE3$_0",
));

impl ImplementationVisitor {
    pub unsafe fn generate_array_length_class_type(
        &self,
        ret: Ptr<VisitResult>,
        class_type: Ptr<ClassType>,
        initializer_results: Ptr<InitializerResults>,
        field: Ptr<Field>,
    ) {
        // DCHECK(field.index);
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(bindings, MapLocalValue);
        bindings.construct();
        let _bindings = rt::guard(bindings);
        {
            rt::local!(range, vector<Field, allocator<Field>>);
            rt::ok!(class_type.compute_all_fields(range));
            let _range = rt::guard(range);
            for f in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if f.index.to_bool_2() {
                    break;
                }
                let fieldname = f.name_and_type.name.p();
                rt::local!(value, VisitResult);
                value.construct_copy(initializer_results.field_value_map.at_string_string(fieldname));
                let _value = rt::guard(value);
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, LocationReference);
                    rt::temp!(t_5, string);
                    rt::temp!(t_2, LocalValue);
                    rt::temp!(t_6, pair<string, LocalValue>);
                    bindings.insert_string_pair({
                        t_6.p().construct_with_u1(fieldname, {
                            if f.const_qualified {
                                t_2.p().construct({
                                    LocationReference::temporary_with_temporary(
                                        t_3.p(),
                                        {
                                            t.p().construct_copy(value);
                                            t.live()
                                        },
                                        {
                                            add_str_copy(t_4.p(), c"initial field ".p(), fieldname);
                                            t_4.live()
                                        },
                                    );
                                    t_3.live()
                                });
                            } else {
                                t_2.p().construct_from_string({
                                    *t_5.p().m() = string::with_value(
                                        c"Non-const fields cannot be used for array lengths.".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                });
                            }
                            t_2.live()
                        });
                        t_6.live()
                    });
                }
            }
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(stack_scope.yield_(ret, {
                rt::ok!(self.generate_array_length_expression(
                    t.p(),
                    field.index.arrow().expr,
                    class_type.nspace(),
                    bindings
                ));
                t.live()
            }));
        }
    }

    pub unsafe fn generate_layout_for_initialization(
        &self,
        ret: Ptr<LayoutForInitialization>,
        class_type: Ptr<ClassType>,
        initializer_results: Ptr<InitializerResults>,
    ) {
        ret.construct();
        let _layout = rt::guard(ret);
        rt::scoped!(VisitResult, offset = VisitResult::new());
        {
            rt::local!(range, vector<Field, allocator<Field>>);
            rt::ok!(class_type.compute_all_fields(range));
            let _range = rt::guard(range);
            let begin: __wrap_iter<Ptr<Field>> = range.begin_mut();
            let end: __wrap_iter<Ptr<Field>> = range.end_mut();
            while !eq_wrap_iter(begin, end) {
                {
                    rt::scoped!(Field, f = Field::new_copy(begin.deref()));
                    if f.offset.has_value() {
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, VisitResult);
                            offset.assign_move({
                                t_2.p().construct(rt::ok!(TypeOracle::get_const_int31_type()), {
                                    utils::to_string(t.p(), f.offset.deref_mut());
                                    t.live()
                                });
                                t_2.live()
                            });
                        }
                    }
                    ret.offsets.index_copy_string(f.name_and_type.name.p()).assign(offset.p());
                    if f.index.to_bool_2() {
                        let mut element_size: usize = 0;
                        rt::scoped!(string, element_size_string = string::new());
                        {
                            rt::temp!(t, OptionalUsizeTuple);
                            let a = (*{
                                rt::ok!(size_of_(t.p(), f.name_and_type.type_));
                                t.live()
                            })
                            .deref_move();
                            Ptr::to(&mut tie_with_2_args(element_size.p(), element_size_string.p()))
                                .assign_move::<string, _>(a);
                        }
                        rt::local!(array_element_size, VisitResult);
                        rt::ok!(cpp_constant(
                            array_element_size,
                            rt::ok!(TypeOracle::get_const_int31_type()),
                            element_size_string.p()
                        ));
                        let _array_element_size = rt::guard(array_element_size);
                        rt::local!(array_length, VisitResult);
                        rt::ok!(self.generate_array_length_class_type(
                            array_length,
                            class_type,
                            initializer_results,
                            f.p()
                        ));
                        let _array_length = rt::guard(array_length);
                        ret.array_lengths.index_copy_string(f.name_and_type.name.p()).assign(array_length);
                        rt::scoped!(Arguments, arguments = Arguments::new());
                        {
                            rt::temp!(t, [VisitResult; 3]);
                            rt::temp!(t_2, VisitResultVector);
                            arguments.parameters.assign_move({
                                *t_2.p().m() =
                                    VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                        ({
                                            {
                                                let a = t.p().cast::<VisitResult>();
                                                a.construct_copy(offset.p());

                                                a.add(1).construct_copy(array_length);

                                                a.add(2).construct_copy(array_element_size);
                                            }
                                            t.live()
                                        })
                                        .raw(),
                                    ));
                                t_2.live()
                            });
                        }
                        {
                            rt::temp!(t, [string; 1]);
                            rt::temp!(t_2, vector<string, allocator<string>>);
                            rt::temp!(t_3, string);
                            rt::temp!(t_4, QualifiedName);
                            rt::temp!(t_5, Arguments);
                            rt::temp!(t_6, TypeVector);
                            rt::temp!(t_7, VisitResult);
                            offset.assign_move({
                                rt::ok!(self.generate_call_qualified_name(
                                    t_7.p(),
                                    {
                                        *t_4.p().m() = QualifiedName::with_namespace_qualification(
                                            {
                                                *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                                    initializer_list::<string>::of(
                                                        ({
                                                            *t.p().m() = [string::with_value(
                                                                *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                                rt::zeroed!(allocator<i8>),
                                                            )];
                                                            t.live()
                                                        })
                                                        .raw(),
                                                    ),
                                                );
                                                t_2.live()
                                            },
                                            {
                                                *t_3.p().m() = string::with_value(
                                                    c"AddIndexedFieldSizeToObjectSize".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_3.live()
                                            },
                                        );
                                        t_4.live()
                                    },
                                    {
                                        *t_5.p().m() = Arguments::new_copy(arguments.p());
                                        t_5.live()
                                    },
                                    {
                                        *t_6.p().m() = TypeVector::new();
                                        t_6.live()
                                    },
                                    false
                                ));
                                t_7.live()
                            });
                        }
                        // DCHECK(f.offset.has_value());
                    }
                }
                begin.inc();
            }
        }
        if rt::ok!(class_type.size()).single_value().to_bool() {
            {
                let mut t = rt::room!(optional_2<usize>);
                rt::temp!(t_2, string);
                rt::temp!(t_3, VisitResult);
                ret.size.assign_move({
                    t_3.p().construct(rt::ok!(TypeOracle::get_const_int31_type()), {
                        utils::to_string(
                            t_2.p(),
                            (*{
                                t = rt::ok!(class_type.size()).single_value();
                                t.p()
                            })
                            .deref_move(),
                        );
                        t_2.live()
                    });
                    t_3.live()
                });
            }
        } else {
            ret.size.assign(offset.p());
        }
        if 1usize.wrapping_shl(rt::ok!(class_type.size()).alignment_log2() as u32) < TargetArchitecture::tagged_size() {
            rt::scoped!(Arguments, arguments = Arguments::new());
            {
                rt::temp!(t, [VisitResult; 1]);
                rt::temp!(t_2, VisitResultVector);
                arguments.parameters.assign_move({
                    *t_2.p().m() = VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                        ({
                            let a = t.p().cast::<VisitResult>();
                            a.construct_copy(ret.size.p());
                            t.live()
                        })
                        .raw(),
                    ));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, [string; 1]);
                rt::temp!(t_2, vector<string, allocator<string>>);
                rt::temp!(t_3, string);
                rt::temp!(t_4, QualifiedName);
                rt::temp!(t_5, Arguments);
                rt::temp!(t_6, TypeVector);
                rt::temp!(t_7, VisitResult);
                ret.size.assign_move({
                    rt::ok!(self.generate_call_qualified_name(
                        t_7.p(),
                        {
                            *t_4.p().m() = QualifiedName::with_namespace_qualification(
                                {
                                    *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            ({
                                                *t.p().m() = [string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                )];
                                                t.live()
                                            })
                                            .raw(),
                                        ),
                                    );
                                    t_2.live()
                                },
                                {
                                    *t_3.p().m() = string::with_value(c"AlignTagged".p(), rt::zeroed!(allocator<i8>));
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            *t_5.p().m() = Arguments::new_copy(arguments.p());
                            t_5.live()
                        },
                        {
                            *t_6.p().m() = TypeVector::new();
                            t_6.live()
                        },
                        false
                    ));
                    t_7.live()
                });
            }
        }
        core::mem::forget(_layout);
    }

    pub unsafe fn visit_new_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<NewExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(self.p()));
        let type_: Ptr<Type> = rt::ok!(TypeVisitor::compute_type(expr.type_));
        let class_type: Ptr<ClassType> = ClassType::dynamic_cast(type_.cast());
        if class_type.is_null() {
            {
                report_error_i8_3::<43, _, 9>(
                    Ptr::new(rt::literal(b"type for new expression must be a class, \"\0")),
                    type_,
                    Ptr::new(rt::literal(b"\" is not\0")),
                );
                return rt::nothing();
            };
        }
        if !class_type.allow_instantiation() {
            // Classes that are only used for testing should never be instantiated.
            {
                report_error_with_2_args::<_, [i8; 54]>(
                    class_type,
                    Ptr::new(rt::literal(b" cannot be allocated with new (it's used for testing)\0")),
                );
                return rt::nothing();
            };
        }
        rt::local!(initializer_results, InitializerResults);
        rt::ok!(self.visit_initializer_results(initializer_results, class_type, expr.initializers.p()));
        let _initializer_results = rt::guard(initializer_results);
        let map_field: Ptr<Field> = rt::ok!(
            class_type
                .lookup_field(Ptr::to(&mut rt::scoped(string::with_value(c"map".p(), rt::zeroed!(allocator<i8>))).0))
        );
        if *map_field.offset.deref() != 0 {
            {
                report_error_with_arg::<Ptr<[i8; 54]>, [i8; 54]>(Ptr::new(rt::literal(
                    b"class initializers must have a map as first parameter\0",
                )));
                return rt::nothing();
            };
        }
        let initializer_fields = initializer_results.field_value_map.p();
        let it_object_map: MapConstIteratorVisitResult =
            initializer_fields.find_string(map_field.name_and_type.name.p());
        rt::scoped!(VisitResult, object_map = VisitResult::new());
        if class_type.is_extern() {
            if eq_tree_const_iterator(it_object_map, initializer_fields.end()) {
                {
                    report_error::<Ptr<string>, 17, string, 21>(
                        Ptr::new(rt::literal(b"Constructor for \0")),
                        class_type.name(),
                        Ptr::new(rt::literal(b" needs Map argument!\0")),
                    );
                    return rt::nothing();
                };
            }
            object_map.assign(it_object_map.arrow().second.p());
        } else {
            if map::ne_tree_const_iterator(it_object_map, initializer_fields.end()) {
                {
                    report_error::<Ptr<string>, 17, string, 62>(
                        Ptr::new(rt::literal(b"Constructor for \0")),
                        class_type.name(),
                        Ptr::new(rt::literal(b" must not specify Map argument; it is automatically inserted.\0")),
                    );
                    return rt::nothing();
                };
            }
            rt::scoped!(Arguments, get_struct_map_arguments = Arguments::new());
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, VisitResult);
                get_struct_map_arguments.parameters.push_back_move_5({
                    rt::ok!(cpp_constant(t_3.p(), rt::ok!(TypeOracle::get_constexpr_instance_type_type()), {
                        add_string(
                            t_2.p(),
                            {
                                capify_string_with_underscores(t.p(), class_type.name());
                                t.live()
                            },
                            c"_TYPE".p(),
                        );
                        t_2.live()
                    }));
                    t_3.live()
                });
            }
            {
                rt::temp!(t, [string; 1]);
                rt::temp!(t_2, vector<string, allocator<string>>);
                rt::temp!(t_3, string);
                rt::temp!(t_5, QualifiedName);
                rt::temp!(t_6, Arguments);
                rt::temp!(t_7, TypeVector);
                rt::temp!(t_4, VisitResult);
                object_map.assign_move({
                    rt::ok!(self.generate_call_qualified_name(
                        t_4.p(),
                        {
                            *t_5.p().m() = QualifiedName::with_namespace_qualification(
                                {
                                    *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            ({
                                                *t.p().m() = [string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                )];
                                                t.live()
                                            })
                                            .raw(),
                                        ),
                                    );
                                    t_2.live()
                                },
                                {
                                    *t_3.p().m() =
                                        string::with_value(c"GetInstanceTypeMap".p(), rt::zeroed!(allocator<i8>));
                                    t_3.live()
                                },
                            );
                            t_5.live()
                        },
                        {
                            *t_6.p().m() = Arguments::new_copy(get_struct_map_arguments.p());
                            t_6.live()
                        },
                        {
                            *t_7.p().m() = TypeVector::new();
                            t_7.live()
                        },
                        false
                    ));
                    t_4.live()
                });
            }
            rt::local!(current_pos, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            current_pos.construct(expr.pos.p());
            let _current_pos = rt::guard(current_pos);
            initializer_results.names.insert(
                __wrap_iter::<Ptr<Ptr<Identifier>>>::from_ptr(initializer_results.names.begin_mut()),
                Ptr::to(&mut make_node_identifier_str(c"map".p())),
            );
            initializer_results
                .field_value_map
                .index_copy_string(map_field.name_and_type.name.p())
                .assign(object_map.p());
        }
        {
            rt::temp!(t, vector<Field, allocator<Field>>);
            rt::ok!(self.check_initializers_wellformed(
                class_type.name(),
                {
                    rt::ok!(class_type.compute_all_fields(t.p()));
                    t.live()
                },
                expr.initializers.p(),
                !class_type.is_extern()
            ));
        }
        rt::local!(layout, LayoutForInitialization);
        rt::ok!(self.generate_layout_for_initialization(layout, class_type, initializer_results));
        let _layout = rt::guard(layout);
        rt::scoped!(Arguments, allocate_arguments = Arguments::new());
        allocate_arguments.parameters.push_back_copy_6(layout.size.p());
        allocate_arguments.parameters.push_back_copy_6(object_map.p());
        {
            rt::temp!(t, VisitResult);
            allocate_arguments.parameters.push_back_move_5({
                rt::ok!(self.generate_bool_constant(t.p(), expr.clear_padding));
                t.live()
            });
        }
        rt::local!(allocate_result, VisitResult);
        rt::ok!(
            self.generate_call_qualified_name(
                allocate_result,
                Ptr::to(
                    &mut rt::scoped(QualifiedName::with_namespace_qualification(
                        Ptr::to(
                            &mut rt::scoped(
                                vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                                    initializer_list::<string>::of(
                                        &rt::scoped([string::with_value(
                                            *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                            rt::zeroed!(allocator<i8>)
                                        )])
                                        .0
                                    )
                                )
                            )
                            .0
                        ),
                        Ptr::to(
                            &mut rt::scoped(string::with_value(c"AllocateFromNew".p(), rt::zeroed!(allocator<i8>))).0
                        )
                    ))
                    .0
                ),
                Ptr::to(&mut rt::scoped(Arguments::new_copy(allocate_arguments.p())).0),
                Ptr::to(
                    &mut rt::scoped(TypeVector::from_initializer_list_ptr(initializer_list::of(&[class_type.cast()])))
                        .0
                ),
                false
            )
        );
        let _allocate_result = rt::guard(allocate_result);
        rt::dcheck!(allocate_result.is_on_stack());
        {
            rt::temp!(t, VisitResult);
            rt::ok!(self.initialize_class(
                class_type,
                {
                    t.p().construct_copy(allocate_result);
                    t.live()
                },
                initializer_results,
                layout
            ));
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, [VisitResult; 1]);
            rt::temp!(t_3, Arguments);
            let mut t_4 = rt::room!([Ptr<Type>; 1]);
            rt::temp!(t_5, TypeVector);
            rt::temp!(t_6, VisitResult);
            rt::ok!(stack_scope.yield_(ret, {
                rt::ok!(self.generate_call(
                    t_6.p(),
                    {
                        *t.p().m() = string::with_value(c"%RawDownCast".p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        *t_3.p().m() = Arguments {
                            parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                ({
                                    let a = t_2.p().cast::<VisitResult>();
                                    a.construct_copy(allocate_result);
                                    t_2.live()
                                })
                                .raw(),
                            )),
                            labels: VectorLocalLabel::new(),
                        };
                        t_3.live()
                    },
                    {
                        *t_5.p().m() = TypeVector::from_initializer_list_ptr(initializer_list::<Ptr<Type>>::of({
                            t_4 = [class_type.cast()];
                            t_4.p().raw()
                        }));
                        t_5.live()
                    },
                    false
                ));
                t_6.live()
            }));
        }
    }

    pub unsafe fn visit_break_statement(&self, stmt: Ptr<BreakStatement>) -> Ptr<Type> {
        let break_label: optional_2<Ptr<Binding<LocalLabel>>> = rt::ok!(self.try_lookup_label(Ptr::to(
            &mut rt::scoped(string::with_value(*BREAK_LABEL_NAME.p(), rt::zeroed!(allocator<i8>))).0
        )));
        if !break_label.to_bool() {
            {
                report_error_with_arg::<Ptr<[i8; 27]>, [i8; 27]>(Ptr::new(rt::literal(
                    b"break used outside of loop\0",
                )));
                return rt::nothing();
            };
        }
        rt::ok!(self.assembler().goto((*break_label.deref_mut()).block));
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_continue_statement(&self, stmt: Ptr<ContinueStatement>) -> Ptr<Type> {
        let continue_label: optional_2<Ptr<Binding<LocalLabel>>> = rt::ok!(self.try_lookup_label(Ptr::to(
            &mut rt::scoped(string::with_value(*CONTINUE_LABEL_NAME.p(), rt::zeroed!(allocator<i8>))).0
        )));
        if !continue_label.to_bool() {
            {
                report_error_with_arg::<Ptr<[i8; 30]>, [i8; 30]>(Ptr::new(rt::literal(
                    b"continue used outside of loop\0",
                )));
                return rt::nothing();
            };
        }
        rt::ok!(self.assembler().goto((*continue_label.deref_mut()).block));
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_for_loop_statement(&self, stmt: Ptr<ForLoopStatement>) -> Ptr<Type> {
        rt::scoped!(
            BlockBindings<LocalValue>,
            loop_bindings = BlockBindings::<LocalValue>::new(ContextualVariable::<
                ValueBindingsManager,
                BindingsManager<LocalValue>,
            >::get())
        );
        if stmt.var_declaration.to_bool() {
            rt::ok!(self.visit_var_declaration_statement_with_block_bindings(
                *stmt.var_declaration.deref_mut(),
                loop_bindings.p()
            ));
        }
        let body_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            false,
        );
        let exit_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(
                &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_value_2(
                    self.assembler().current_stack(),
                ))
                .0,
            ),
            false,
        );
        let header_block: Ptr<Block> = self.assembler().new_block(
            Ptr::to(&mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0),
            false,
        );
        rt::ok!(self.assembler().goto(header_block));
        self.assembler().bind(header_block);
        // The continue label is where "continue" statements jump to. If no action
        // expression is provided, we jump directly to the header.
        let mut continue_block = header_block;
        // The action label is only needed when an action expression was provided.
        let mut action_block: Ptr<Block> = Ptr::null();
        if stmt.action.to_bool() {
            action_block = self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0,
                ),
                false,
            );
            // The action expression needs to be executed on a continue.
            continue_block = action_block;
        }
        if stmt.test.to_bool() {
            rt::ok!(self.generate_expression_branch(*stmt.test.deref_mut(), body_block, exit_block));
        } else {
            rt::ok!(self.assembler().goto(body_block));
        }
        self.assembler().bind(body_block);
        {
            rt::local!(activator, BreakContinueActivator);
            activator.construct(exit_block, continue_block);
            let _activator = rt::guard(activator);
            let body_result: Ptr<Type> = rt::ok!(self.visit_statement(stmt.body));
            if body_result != rt::ok!(TypeOracle::get_never_type()) {
                rt::ok!(self.assembler().goto(continue_block));
            }
        }
        if stmt.action.to_bool() {
            self.assembler().bind(action_block);
            let action_result: Ptr<Type> = rt::ok!(self.visit_statement(*stmt.action.deref_mut()));
            if action_result != rt::ok!(TypeOracle::get_never_type()) {
                rt::ok!(self.assembler().goto(header_block));
            }
        }
        self.assembler().bind(exit_block);
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_spread_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<SpreadExpression>) {
        {
            report_error_with_arg::<Ptr<[i8; 96]>, [i8; 96]>(Ptr::new(rt::literal(
                b"spread operators are only currently supported in indexed class field initialization expressions\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn generate_rust(&self, dir: Ptr<string>) {
        {
            rt::local!(range, vector<SourceId, allocator<SourceId>>);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for file in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let mut code = rt::room!(string);
                GlobalContext::generated_per_file(file).rust_file.str(code.p());
                let _code = rt::guard(code.p());
                if !code.empty() {
                    rt::ok!(RustBorder::add_file(file, code.p()));
                }
            }
        }
        {
            rt::local!(range, MapStringBasicStringString);
            rt::ok!(RustBorder::files(range));
            let _range = rt::guard(range);
            let begin: MapIteratorStringConst = range.begin_mut_3();
            let end: MapIteratorStringConst = range.end_mut_2();
            while ne(begin, end) {
                let parts: Ptr<pair<string, string>> = begin.deref();
                let name = parts.first.p();
                let content = parts.second.p();
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    self.write_file(
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string_copy(t.p(), dir, c"/".p());
                                    t.live()
                                },
                                name,
                            );
                            t_2.live()
                        },
                        content,
                    );
                }
                begin.inc();
            }
        }
    }

    pub unsafe fn generate_implementation(&self, dir: Ptr<string>) {
        {
            rt::local!(range, vector<SourceId, allocator<SourceId>>);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for file in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let mut base_filename = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_string_string(
                        base_filename.p(),
                        {
                            add_string_copy(t.p(), dir, c"/".p());
                            t.live()
                        },
                        {
                            rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t_2.p(), file));
                            t_2.live()
                        },
                    );
                }
                let _base_filename = rt::guard(base_filename.p());
                let streams: Ptr<PerFileStreams> = GlobalContext::generated_per_file(file);
                let mut csa_cc = rt::room!(string);
                streams.csa_ccfile.str(csa_cc.p());
                let _csa_cc = rt::guard(csa_cc.p());
                // Insert missing builtin includes where the marker is.
                {
                    let pos: usize = csa_cc.find_str(*BUILTIN_INCLUDES_MARKER.p(), 0);
                    check_ne!(pos, c"pos != std::string::npos");
                    rt::scoped!(string, includes = string::new());
                    let begin: __tree_const_iterator<SourceId, Ptr<__tree_node_2<SourceId>>> =
                        streams.required_builtin_includes.begin_mut_2();
                    let end: __tree_const_iterator<SourceId, Ptr<__tree_node_2<SourceId>>> =
                        streams.required_builtin_includes.end_mut_2();
                    while ne_tree_const_iterator(begin, end) {
                        'next: {
                            let include: Ptr<SourceId> = begin.deref();
                            // A field built from the layout JSON is positioned at the C++
                            // header that declares it, which has no generated counterpart to
                            // include.
                            if !string_ends_with(
                                SourceFileMap::path_from_v8_root(*include),
                                Ptr::to(&mut rt::scoped(string::with_value(c".tq".p(), rt::zeroed!(allocator<i8>))).0),
                            ) {
                                break 'next;
                            }
                            rt::local!(include_file, string);
                            rt::ok!(SourceFileMap::path_from_v8_root_without_extension(include_file, *include));
                            let _include_file = rt::guard(include_file);
                            includes.add_assign_2(c"#include \"torque-generated/".p());
                            includes.add_assign(include_file);
                            includes.add_assign_2(c"-tq-csa.h\"\n".p());
                        }
                        begin.inc();
                    }
                    let diff =
                        (includes.size() as isize).wrapping_sub(rt::strlen(*BUILTIN_INCLUDES_MARKER.p()) as isize);
                    for rule in rt::each(streams.csa_cc_rules.begin_mut().__i, streams.csa_cc_rules.end_mut().__i) {
                        if rule.begin as isize >= pos as isize {
                            rule.m().begin = rule.begin.wrapping_add(diff as usize);
                            rule.m().end = rule.end.wrapping_add(diff as usize);
                        }
                    }
                    csa_cc.replace(pos, rt::strlen(*BUILTIN_INCLUDES_MARKER.p()), includes.p());
                }
                if GlobalContext::has_kythe_inline_metadata() {
                    rt::local!(ss, stringstream);
                    ss.construct();
                    let _ss = rt::guard(ss);
                    emit_kythe_inline_metadata(
                        ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        streams.csa_cc_rules.p(),
                    );
                    {
                        rt::temp!(t, string);
                        csa_cc.add_assign({
                            ss.str(t.p());
                            t.live()
                        });
                    }
                }
                // TODO(torque-builder): Pass file directly.
                {
                    rt::temp!(t, string);
                    self.write_file(
                        {
                            add_string_copy(t.p(), base_filename.p(), c"-tq-csa.cc".p());
                            t.live()
                        },
                        csa_cc.p(),
                    );
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    self.write_file(
                        {
                            add_string_copy(t.p(), base_filename.p(), c"-tq-csa.h".p());
                            t.live()
                        },
                        {
                            streams.csa_headerfile.str(t_2.p());
                            t_2.live()
                        },
                    );
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    self.write_file(
                        {
                            add_string_copy(t.p(), base_filename.p(), c"-tq.cc".p());
                            t.live()
                        },
                        {
                            streams.class_definition_ccfile.str(t_2.p());
                            t_2.live()
                        },
                    );
                }
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            self.write_file(
                {
                    add_string_copy(t.p(), dir, c"/debug-macros.h".p());
                    t.live()
                },
                {
                    self.debug_macros_h.str(t_2.p());
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            self.write_file(
                {
                    add_string_copy(t.p(), dir, c"/debug-macros.cc".p());
                    t.live()
                },
                {
                    self.debug_macros_cc.str(t_2.p());
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn generate_macro_function_declaration(&self, ret: Ptr<Function>, macro_: Ptr<Macro>) {
        {
            rt::temp!(t, string);
            rt::ok!(self.generate_function(
                ret,
                Ptr::null(),
                {
                    if matches!(self.output_type, OutputType::CCDebug) {
                        macro_.dyn_cc_debug_name(t.p());
                    } else {
                        *t.p().m() = string::new_copy(macro_.external_name());
                    }
                    t.live()
                },
                macro_.signature(),
                macro_.parameter_names(),
                /* pass_code_assembler_state= */ true,
                /* generated_parameter_names= */ Ptr::null()
            ));
        }
        let _f = rt::guard(ret);
        // Emit `anchor_anchor` (`/kythe/edge/ref/call`) metadata on standalone
        // `*-tq-csa.{h,cc}` macro declarations/definitions rather than
        // `anchor_defines` (`%/kythe/edge/generates`) because Kythe's `generates`
        // collapsing currently only merges `defines` and incoming calls, not outgoing
        // `ref/call` edges where the generated C++ function is the caller
        // (b/541055917).
        let ident_pos: SourcePosition = macro_.identifier_position();
        if GlobalContext::has_kythe_inline_metadata()
            && matches!(self.output_type, OutputType::CSA)
            && ident_pos.is_valid()
        {
            let src_begin = ident_pos.start.offset as usize;
            let src_end = ident_pos.end.offset as usize;
            rt::local!(vname_path, string);
            kythe_source_file_path(vname_path, ident_pos.source);
            let _vname_path = rt::guard(vname_path);
            {
                rt::temp!(t, GenerateMacroFunctionDeclarationClosure);
                rt::temp!(t_2, function_7<*mut ostream, usize>);
                ret.set_kythe_callback({
                    t_2.p().construct_2::<GenerateMacroFunctionDeclarationClosure>({
                        *t.p().m() = GenerateMacroFunctionDeclarationClosure {
                            src_begin,
                            src_end,
                            vname_path: string::new_move(vname_path),
                        };
                        t.live()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateMacroFunctionDeclarationClosure {
    pub src_begin: usize,
    pub src_end: usize,
    pub vname_path: string,
}

impl GenerateMacroFunctionDeclarationClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { src_begin: other.src_begin, src_end: other.src_end, vname_path: string::new_move(other.vname_path.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { src_begin: other.src_begin, src_end: other.src_end, vname_path: string::new_copy(other.vname_path.p()) }
    }

    #[inline]
    pub unsafe fn call(&self, stream: Ptr<ostream>, begin: usize, end: usize) {
        if ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::has_scope() {
            let streams = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
            if !streams.is_null() {
                if stream == streams.csa_headerfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast() {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, KytheInlineMetadata);
                        streams.csa_header_rules.push_back_move_5({
                            KytheInlineMetadata::call_anchor(t_2.p(), begin, end, self.src_begin, self.src_end, {
                                *t.p().m() = string::new_copy(self.vname_path.p());
                                t.live()
                            });
                            t_2.live()
                        });
                    }
                } else if stream == streams.csa_ccfile.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast() {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, KytheInlineMetadata);
                        streams.csa_cc_rules.push_back_move_5({
                            KytheInlineMetadata::call_anchor(t_2.p(), begin, end, self.src_begin, self.src_end, {
                                *t.p().m() = string::new_copy(self.vname_path.p());
                                t.live()
                            });
                            t_2.live()
                        });
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.vname_path.destroy(); }
}

impl rt::Destroy for GenerateMacroFunctionDeclarationClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenerateMacroFunctionDeclarationClosure) {
        GenerateMacroFunctionDeclarationClosure::destroy(&*this)
    }
}

rt::forward!(GenerateMacroFunctionDeclarationClosure as NewCopyGenerateExportedMacrosAssemblerClosure: new_copy(other: Ptr<GenerateMacroFunctionDeclarationClosure>) -> Self = Self::new_copy);

pub static GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(
        c"ZN2v88internal6torque21ImplementationVisitor32GenerateMacroFunctionDeclarationEPNS1_5MacroEE3$_0",
    ));

impl ImplementationVisitor {
    pub unsafe fn generate_function(
        &self,
        ret: Ptr<Function>,
        owner: Ptr<Class>,
        name: Ptr<string>,
        signature: Ptr<Signature>,
        parameter_names: Ptr<NameVector>,
        pass_code_assembler_state: bool,
        generated_parameter_names: Ptr<vector<string, allocator<string>>>,
    ) {
        ret.construct(owner, Ptr::to(&mut rt::scoped(string::new_copy(name)).0));
        let _f = rt::guard(ret);
        ret.set_inline(false);
        // Set return type.
        // TODO(torque-builder): Consider an overload of set_return_type that handles
        // this.
        if signature.return_type.is_void_or_never() {
            ret.set_return_type(Ptr::to(
                &mut rt::scoped(string::with_value(c"void".p(), rt::zeroed!(allocator<i8>))).0,
            ));
        } else if matches!(self.output_type, OutputType::CCDebug) {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_4, string);
                ret.set_return_type({
                    add_string(
                        t_4.p(),
                        {
                            add_string_string(
                                t_2.p(),
                                {
                                    *t.p().m() = string::with_value(c"Value<".p(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                },
                                {
                                    rt::ok!(signature.return_type.dyn_get_debug_type(t_3.p()));
                                    t_3.live()
                                },
                            );
                            t_2.live()
                        },
                        c">".p(),
                    );
                    t_4.live()
                });
            }
        } else {
            rt::dcheck!(matches!(self.output_type, OutputType::CSA));
            {
                rt::temp!(t, string);
                ret.set_return_type({
                    if signature.return_type.dyn_is_constexpr() {
                        rt::ok!(signature.return_type.tagglified_cpp_type_name(t.p()));
                    } else {
                        rt::ok!(signature.return_type.get_generated_type_name(t.p()));
                    }
                    t.live()
                });
            }
        }
        let mut ignore_first_parameter = true;
        if matches!(self.output_type, OutputType::CCDebug) {
            ret.add_parameter(
                Ptr::to(&mut rt::scoped(string::with_value(c"d::MemoryAccessor".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"accessor".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::new()).0),
            );
        } else if matches!(self.output_type, OutputType::CSA) && pass_code_assembler_state {
            ret.add_parameter(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"compiler::CodeAssemblerState*".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(&mut rt::scoped(string::with_value(c"state_".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::new()).0),
            );
        } else {
            ignore_first_parameter = false;
        }
        // TODO(torque-builder): Consider an overload for add_parameter that handles
        // this.
        // DCHECK_GE(signature.types().size(), parameter_names.size());
        let mut i: usize = 0;
        while i < signature.types().size() {
            {
                let parameter_type = *signature.types().index(i);
                rt::scoped!(string, type_ = string::new());
                if matches!(self.output_type, OutputType::CCDebug) {
                    {
                        rt::temp!(t, string);
                        type_.assign_move({
                            rt::ok!(parameter_type.dyn_get_debug_type(t.p()));
                            t.live()
                        });
                    }
                } else if parameter_type.dyn_is_constexpr() {
                    {
                        rt::temp!(t, string);
                        type_.assign_move({
                            rt::ok!(parameter_type.tagglified_cpp_type_name(t.p()));
                            t.live()
                        });
                    }
                } else {
                    {
                        rt::temp!(t, string);
                        type_.assign_move({
                            rt::ok!(parameter_type.get_generated_type_name(t.p()));
                            t.live()
                        });
                    }
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    ret.add_parameter(
                        {
                            *t.p().m() = string::new_move(type_.p());
                            t.live()
                        },
                        {
                            self.external_parameter_name(t_3.p(), {
                                if i < parameter_names.size() {
                                    *t_2.p().m() = string::new_copy((*parameter_names.index(i)).value.p());
                                } else {
                                    to_string_usize(t_2.p().raw(), i);
                                }
                                t_2.live()
                            });
                            t_3.live()
                        },
                        {
                            *t_4.p().m() = string::new();
                            t_4.live()
                        },
                    );
                }
            }
            i += 1;
        }
        for label_info in rt::each(signature.labels.begin().__i, signature.labels.end().__i) {
            if matches!(self.output_type, OutputType::CCDebug) {
                {
                    report_error_with_arg::<Ptr<[i8; 57]>, [i8; 57]>(Ptr::new(rt::literal(
                        b"Macros that generate runtime code can't have label exits\0",
                    )));
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                ret.add_parameter(
                    {
                        *t.p().m() =
                            string::with_value(c"compiler::CodeAssemblerLabel*".p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        self.external_label_name(t_2.p(), label_info.name.value.p());
                        t_2.live()
                    },
                    {
                        *t_3.p().m() = string::new();
                        t_3.live()
                    },
                );
            }
            let mut i: usize = 0;
            for type_ in rt::values(label_info.types.begin().__i, label_info.types.end().__i) {
                rt::scoped!(string, generated_type_name = string::new());
                if type_.struct_supertype().to_bool() {
                    generated_type_name.assign_str_2(c"\n#error no structs allowed in labels\n".p());
                } else {
                    generated_type_name.assign_str_2(c"compiler::TypedCodeAssemblerVariable<".p());
                    {
                        rt::temp!(t, string);
                        generated_type_name.add_assign({
                            rt::ok!(type_.get_generated_t_node_type_name(t.p()));
                            t.live()
                        });
                    }
                    generated_type_name.add_assign_2(c">*".p());
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    ret.add_parameter(
                        {
                            *t.p().m() = string::new_copy(generated_type_name.p());
                            t.live()
                        },
                        {
                            self.external_label_parameter_name(t_2.p(), label_info.name.value.p(), i);
                            t_2.live()
                        },
                        {
                            *t_3.p().m() = string::new();
                            t_3.live()
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        if !generated_parameter_names.is_null() {
            {
                rt::temp!(t, vector<string, allocator<string>>);
                generated_parameter_names.assign_move_vector({
                    ret.get_parameter_names(t.p());
                    t.live()
                });
            }
            if ignore_first_parameter {
                // DCHECK(!generated_parameter_names->empty());
                generated_parameter_names.erase_string(__wrap_iter::from_ptr(generated_parameter_names.begin_mut()));
            }
        }
        core::mem::forget(_f);
    }
}

pub unsafe fn fail_callable_lookup(
    reason: Ptr<string>,
    name: Ptr<QualifiedName>,
    parameter_types: Ptr<TypeVector>,
    labels: Ptr<VectorLocalLabel>,
    candidates: Ptr<vector<Signature, allocator<Signature>>>,
    inapplicable_generics: Ptr<VectorGenericCallable>,
) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    print_str(
        rt::ok!(print_type_vector(
            print_str(
                print_qualified_name(
                    print_str(
                        print_string(
                            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p()),
                            reason
                        ),
                        c": \n  ".p()
                    ),
                    name
                ),
                c"(".p()
            ),
            parameter_types
        )),
        c")".p(),
    );
    if !labels.empty() {
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" labels ".p());
        let mut i: usize = 0;
        while i < labels.size() {
            print_str(
                rt::ok!(print_type_vector(
                    print_str(
                        print_string(
                            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            (*labels.index(i)).name()
                        ),
                        c"(".p()
                    ),
                    (*labels.index(i)).parameter_types.p()
                )),
                c")".p(),
            );
            i += 1;
        }
    }
    print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\ncandidates are:".p());
    {
        for signature in rt::each(candidates.begin().__i, candidates.end().__i) {
            print_qualified_name(
                print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  ".p()),
                name,
            );
            rt::ok!(print_signature(
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                signature,
                false
            ));
        }
    }
    if !inapplicable_generics.empty() {
        print_str(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            c"\nfailed to instantiate all of these generic declarations:".p(),
        );
        for failure in rt::each(inapplicable_generics.begin().__i, inapplicable_generics.end().__i) {
            let generic = failure.first;
            let fail_reason = failure.second.p();
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"\n  ".p(),
                                        ),
                                        generic.name(),
                                    ),
                                    c" defined at ".p(),
                                ),
                                {
                                    position_as_string(t.p(), generic.position());
                                    t.live()
                                },
                            ),
                            c":\n    ".p(),
                        ),
                        fail_reason,
                    ),
                    c"\n".p(),
                );
            }
        }
    }
    {
        rt::temp!(t, string);
        {
            report_error_with_arg::<string, string>({
                stream.str(t.p());
                t.live()
            });
            return rt::nothing();
        }
    }
}

pub unsafe fn get_or_create_specialization(key: Ptr<SpecializationKey<GenericCallable>>) -> Ptr<Callable> {
    let specialization: optional_2<Ptr<Callable>> = key.generic.get_specialization(key.specialized_types.p());
    if specialization.to_bool() {
        return *specialization.deref_mut();
    }
    rt::ok!(DeclarationVisitor::specialize_implicit(key))
}

impl ImplementationVisitor {
    pub unsafe fn try_lookup_local_value(&self, name: Ptr<string>) -> optional_2<Ptr<Binding<LocalValue>>> {
        rt::ok!(ContextualVariable::<ValueBindingsManager, BindingsManager<LocalValue>>::get().try_lookup(name))
    }

    pub unsafe fn try_lookup_label(&self, name: Ptr<string>) -> optional_2<Ptr<Binding<LocalLabel>>> {
        rt::ok!(ContextualVariable::<LabelBindingsManager, BindingsManager<LocalLabel>>::get().try_lookup(name))
    }

    pub unsafe fn lookup_label(&self, name: Ptr<string>) -> Ptr<Binding<LocalLabel>> {
        let label: optional_2<Ptr<Binding<LocalLabel>>> = rt::ok!(self.try_lookup_label(name));
        if !label.to_bool() {
            {
                report_error_4::<Ptr<string>, 19, _>(Ptr::new(rt::literal(b"cannot find label \0")), name);
                return rt::nothing();
            };
        }
        *label.deref_mut()
    }

    pub unsafe fn lookup_simple_label(&self, name: Ptr<string>) -> Ptr<Block> {
        let label = self.lookup_label(name).cast::<LocalLabel>();
        if !label.parameter_types.empty() {
            report_error_type_vector(
                Ptr::new(rt::literal(b"label \0")),
                name,
                Ptr::new(rt::literal(b"was expected to have no parameters, but has parameters (\0")),
                label.parameter_types.p(),
                Ptr::new(rt::literal(b")\0")),
            );
        }
        label.block
    }

    /// Try to lookup a callable with the provided argument types. Do not report
    /// an error if no matching callable was found, but return false instead.
    /// This is used to test the presence of overloaded field accessors.
    pub unsafe fn test_lookup_callable(&self, name: Ptr<QualifiedName>, parameter_types: Ptr<TypeVector>) -> bool {
        rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
        rt::temp!(t_2, VectorLocalLabel);
        rt::temp!(t_3, TypeVector);
        !rt::ok!(self.lookup_callable_declaration_container_declarable(
            name,
            {
                rt::ok!(Declarations::try_lookup(t.p(), name));
                t.live()
            },
            parameter_types,
            {
                *t_2.p().m() = VectorLocalLabel::new();
                t_2.live()
            },
            {
                *t_3.p().m() = TypeVector::new();
                t_3.live()
            },
            true
        ))
        .is_null()
    }

    pub unsafe fn infer_specialization_types(
        &self,
        ret: Ptr<TypeArgumentInference>,
        generic: Ptr<GenericCallable>,
        explicit_specialization_types: Ptr<TypeVector>,
        explicit_arguments: Ptr<TypeVector>,
    ) {
        rt::scoped!(VectorTypePtr, all_arguments = VectorTypePtr::new());
        let parameters = generic.declaration().parameters.p();
        let mut i: usize = 0;
        while i < parameters.implicit_count {
            let val: optional_2<Ptr<Binding<LocalValue>>> =
                rt::ok!(self.try_lookup_local_value((*parameters.names.index(i)).value.p()));
            {
                rt::temp!(t, LocationReference);
                all_arguments.push_back_move_4(if val.to_bool() {
                    rt::ok!(
                        ({
                            rt::ok!((*val.deref_mut()).get_location_reference(t.p(), *val.deref_mut()));
                            t.live()
                        })
                        .referenced_type()
                    )
                } else {
                    optional_2::<Ptr<Type>>::from_nullopt_t(NULLOPT)
                });
            }
            i += 1;
        }
        for explicit_argument in rt::values(explicit_arguments.begin().__i, explicit_arguments.end().__i) {
            all_arguments.push_back_move_4(optional_2::from_value_2(explicit_argument));
        }
        rt::ok!(generic.infer_specialization_types(ret, explicit_specialization_types, all_arguments.p()));
    }

    pub unsafe fn lookup_callable_declaration_container_declarable(
        &self,
        name: Ptr<QualifiedName>,
        declaration_container: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>,
        parameter_types: Ptr<TypeVector>,
        labels: Ptr<VectorLocalLabel>,
        specialization_types: Ptr<TypeVector>,
        silence_errors: bool,
    ) -> Ptr<Callable> {
        rt::scoped!(
            vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>,
            overloads = vector::<Ptr<Declarable>, allocator<Ptr<Declarable>>>::new()
        );
        rt::scoped!(vector<Signature, allocator<Signature>>, overload_signatures = vector::<Signature, allocator<Signature>>::new());
        rt::scoped!(VectorGenericCallable, inapplicable_generics = VectorGenericCallable::new());
        for declarable in rt::values(declaration_container.begin().__i, declaration_container.end().__i) {
            let generic: Ptr<GenericCallable> = GenericCallable::dynamic_cast(declarable);
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(self.infer_specialization_types(inference, generic, specialization_types, parameter_types));
                let _inference = rt::guard(inference);
                if inference.has_failed() {
                    {
                        rt::temp!(t, pair<Ptr<GenericCallable>, string>);
                        inapplicable_generics.push_back_move_3({
                            make_pair_2::<Ptr<Ptr<GenericCallable>>, Ptr<string>, Ptr<GenericCallable>, string, _>(
                                t.p(),
                                generic,
                                inference.get_failure_reason(),
                            );
                            t.live()
                        });
                    }
                    continue;
                }
                overloads.push_back_move_4(generic.cast());
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::temp!(t_2, Signature);
                    overload_signatures.push_back_move_5({
                        rt::ok!(DeclarationVisitor::make_specialized_signature(t_2.p(), {
                            let v = t.p();
                            v.m().generic = generic;
                            inference.get_result(v.specialized_types.p());
                            t.live()
                        }));
                        t_2.live()
                    });
                }
            } else {
                let callable: Ptr<Callable> = Callable::dynamic_cast(declarable);
                if !callable.is_null() {
                    overloads.push_back_move_4(callable.cast());
                    overload_signatures.push_back_copy_6(callable.signature());
                }
            }
        }
        // Indices of candidates in overloads/overload_signatures.
        rt::scoped!(vector<usize, allocator<usize>>, candidates = vector::<usize, allocator<usize>>::new());
        {
            let mut i: usize = 0;
            while i < overloads.size() {
                let signature: Ptr<Signature> = overload_signatures.index_mut(i);
                if rt::ok!(is_compatible_signature(signature, parameter_types, labels.size())) {
                    candidates.push_back_copy_usize(i);
                }
                i = i.wrapping_add(1);
            }
        }
        if overloads.empty() && inapplicable_generics.empty() {
            if silence_errors {
                return Ptr::null();
            }
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            print_qualified_name(
                print_str(
                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"no matching declaration found for ".p(),
                ),
                name,
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        } else if candidates.empty() {
            if silence_errors {
                return Ptr::null();
            }
            rt::ok!(fail_callable_lookup(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"cannot find suitable callable with name".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                name,
                parameter_types,
                labels,
                overload_signatures.p(),
                Ptr::to(&mut rt::scoped(VectorGenericCallable::new_copy_3(inapplicable_generics.p())).0)
            ));
        }
        let is_better_candidate =
            LookupCallableClosureDeclarable { overload_signatures: overload_signatures.p(), types: parameter_types };
        let best = *rt::ok!(min_element(candidates.begin_mut(), candidates.end_mut(), is_better_candidate)).deref();
        // This check is contained in libstdc++'s std::min_element.
        // DCHECK(!is_better_candidate(best, best));
        for candidate in rt::values(candidates.begin_mut().__i, candidates.end_mut().__i) {
            if candidate != best && !rt::ok!(is_better_candidate.call(best, candidate)) {
                rt::scoped!(vector<Signature, allocator<Signature>>, candidate_signatures = vector::<Signature, allocator<Signature>>::new());
                candidate_signatures.reserve_5(candidates.size());
                for i in rt::values(candidates.begin_mut().__i, candidates.end_mut().__i) {
                    candidate_signatures.push_back_copy_6(overload_signatures.index_mut(i));
                }
                rt::ok!(fail_callable_lookup(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"ambiguous callable ".p(), rt::zeroed!(allocator<i8>))).0
                    ),
                    name,
                    parameter_types,
                    labels,
                    candidate_signatures.p(),
                    Ptr::to(&mut rt::scoped(VectorGenericCallable::new_copy_3(inapplicable_generics.p())).0)
                ));
            }
        }
        let result: Ptr<Callable> = {
            let generic: Ptr<GenericCallable> = GenericCallable::dynamic_cast(*overloads.index_mut(best));
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(self.infer_specialization_types(inference, generic, specialization_types, parameter_types));
                let _inference = rt::guard(inference);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::ok!(get_or_create_specialization({
                        let v = t.p();
                        v.m().generic = generic;
                        inference.get_result(v.specialized_types.p());
                        t.live()
                    }))
                }
            } else {
                Callable::cast(*overloads.index_mut(best))
            }
        };
        let caller_size: usize = parameter_types.size();
        let callee_size: usize = result.signature().types().size().wrapping_sub(result.signature().implicit_count);
        if caller_size != callee_size && !result.signature().parameter_types.var_args {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                rt::ok!(print_callable(
                                    print_str(
                                        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"parameter count mismatch calling ".p()
                                    ),
                                    result
                                )),
                                c" - expected ".p(),
                            ),
                            {
                                to_string_usize(t.p().raw(), callee_size);
                                t.live()
                            },
                        ),
                        c", found ".p(),
                    ),
                    {
                        to_string_usize(t_2.p().raw(), caller_size);
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        result
    }

    pub unsafe fn lookup_callable_declaration_container_method(
        &self,
        name: Ptr<QualifiedName>,
        declaration_container: Ptr<vector<Ptr<Method>, allocator<Ptr<Method>>>>,
        parameter_types: Ptr<TypeVector>,
        labels: Ptr<VectorLocalLabel>,
        specialization_types: Ptr<TypeVector>,
        silence_errors: bool,
    ) -> Ptr<Callable> {
        rt::scoped!(
            vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>,
            overloads = vector::<Ptr<Declarable>, allocator<Ptr<Declarable>>>::new()
        );
        rt::scoped!(vector<Signature, allocator<Signature>>, overload_signatures = vector::<Signature, allocator<Signature>>::new());
        rt::scoped!(VectorGenericCallable, inapplicable_generics = VectorGenericCallable::new());
        for declarable in rt::values(declaration_container.begin().__i, declaration_container.end().__i) {
            let generic: Ptr<GenericCallable> = GenericCallable::dynamic_cast(declarable.cast());
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(self.infer_specialization_types(inference, generic, specialization_types, parameter_types));
                let _inference = rt::guard(inference);
                if inference.has_failed() {
                    {
                        rt::temp!(t, pair<Ptr<GenericCallable>, string>);
                        inapplicable_generics.push_back_move_3({
                            make_pair_2::<Ptr<Ptr<GenericCallable>>, Ptr<string>, Ptr<GenericCallable>, string, _>(
                                t.p(),
                                generic,
                                inference.get_failure_reason(),
                            );
                            t.live()
                        });
                    }
                    continue;
                }
                overloads.push_back_move_4(generic.cast());
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::temp!(t_2, Signature);
                    overload_signatures.push_back_move_5({
                        rt::ok!(DeclarationVisitor::make_specialized_signature(t_2.p(), {
                            let v = t.p();
                            v.m().generic = generic;
                            inference.get_result(v.specialized_types.p());
                            t.live()
                        }));
                        t_2.live()
                    });
                }
            } else {
                let callable: Ptr<Callable> = Callable::dynamic_cast(declarable.cast());
                if !callable.is_null() {
                    overloads.push_back_move_4(callable.cast());
                    overload_signatures.push_back_copy_6(callable.signature());
                }
            }
        }
        // Indices of candidates in overloads/overload_signatures.
        rt::scoped!(vector<usize, allocator<usize>>, candidates = vector::<usize, allocator<usize>>::new());
        {
            let mut i: usize = 0;
            while i < overloads.size() {
                let signature: Ptr<Signature> = overload_signatures.index_mut(i);
                if rt::ok!(is_compatible_signature(signature, parameter_types, labels.size())) {
                    candidates.push_back_copy_usize(i);
                }
                i = i.wrapping_add(1);
            }
        }
        if overloads.empty() && inapplicable_generics.empty() {
            if silence_errors {
                return Ptr::null();
            }
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            print_qualified_name(
                print_str(
                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"no matching declaration found for ".p(),
                ),
                name,
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        } else if candidates.empty() {
            if silence_errors {
                return Ptr::null();
            }
            rt::ok!(fail_callable_lookup(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"cannot find suitable callable with name".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                name,
                parameter_types,
                labels,
                overload_signatures.p(),
                Ptr::to(&mut rt::scoped(VectorGenericCallable::new_copy_3(inapplicable_generics.p())).0)
            ));
        }
        let is_better_candidate =
            LookupCallableClosureMethod { overload_signatures: overload_signatures.p(), parameter_types };
        let best = *rt::ok!(min_element(candidates.begin_mut(), candidates.end_mut(), is_better_candidate)).deref();
        // This check is contained in libstdc++'s std::min_element.
        // DCHECK(!is_better_candidate(best, best));
        for candidate in rt::values(candidates.begin_mut().__i, candidates.end_mut().__i) {
            if candidate != best && !rt::ok!(is_better_candidate.call(best, candidate)) {
                rt::scoped!(vector<Signature, allocator<Signature>>, candidate_signatures = vector::<Signature, allocator<Signature>>::new());
                candidate_signatures.reserve_5(candidates.size());
                for i in rt::values(candidates.begin_mut().__i, candidates.end_mut().__i) {
                    candidate_signatures.push_back_copy_6(overload_signatures.index_mut(i));
                }
                rt::ok!(fail_callable_lookup(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"ambiguous callable ".p(), rt::zeroed!(allocator<i8>))).0
                    ),
                    name,
                    parameter_types,
                    labels,
                    candidate_signatures.p(),
                    Ptr::to(&mut rt::scoped(VectorGenericCallable::new_copy_3(inapplicable_generics.p())).0)
                ));
            }
        }
        let result: Ptr<Callable> = {
            let generic: Ptr<GenericCallable> = GenericCallable::dynamic_cast(*overloads.index_mut(best));
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(self.infer_specialization_types(inference, generic, specialization_types, parameter_types));
                let _inference = rt::guard(inference);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::ok!(get_or_create_specialization({
                        let v = t.p();
                        v.m().generic = generic;
                        inference.get_result(v.specialized_types.p());
                        t.live()
                    }))
                }
            } else {
                Callable::cast(*overloads.index_mut(best))
            }
        };
        let caller_size: usize = parameter_types.size();
        let callee_size: usize = result.signature().types().size().wrapping_sub(result.signature().implicit_count);
        if caller_size != callee_size && !result.signature().parameter_types.var_args {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                rt::ok!(print_callable(
                                    print_str(
                                        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"parameter count mismatch calling ".p()
                                    ),
                                    result
                                )),
                                c" - expected ".p(),
                            ),
                            {
                                to_string_usize(t.p().raw(), callee_size);
                                t.live()
                            },
                        ),
                        c", found ".p(),
                    ),
                    {
                        to_string_usize(t_2.p().raw(), caller_size);
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupCallableClosureMethod {
    pub overload_signatures: Ptr<vector<Signature, allocator<Signature>>>,
    pub parameter_types: Ptr<TypeVector>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupCallableClosureDeclarable {
    pub overload_signatures: Ptr<vector<Signature, allocator<Signature>>>,
    pub types: Ptr<TypeVector>,
}

impl LookupCallableClosureDeclarable {
    #[inline]
    pub unsafe fn call(&self, a: usize, b: usize) -> bool {
        rt::temp!(t, TypeVector);
        rt::temp!(t_3, ParameterDifference);
        rt::temp!(t_2, TypeVector);
        rt::temp!(t_4, ParameterDifference);
        ({
            *t_3.p().m() = rt::ok!(ParameterDifference::new(
                {
                    self.overload_signatures.index_mut(a).get_explicit_types(t.p());
                    t.live()
                },
                self.types
            ));
            t_3.live()
        })
        .strictly_better_than({
            *t_4.p().m() = rt::ok!(ParameterDifference::new(
                {
                    self.overload_signatures.index_mut(b).get_explicit_types(t_2.p());
                    t_2.live()
                },
                self.types
            ));
            t_4.live()
        })
    }
}

impl LookupCallableClosureMethod {
    #[inline]
    pub unsafe fn call(&self, a: usize, b: usize) -> bool {
        rt::temp!(t, TypeVector);
        rt::temp!(t_3, ParameterDifference);
        rt::temp!(t_2, TypeVector);
        rt::temp!(t_4, ParameterDifference);
        ({
            *t_3.p().m() = rt::ok!(ParameterDifference::new(
                {
                    self.overload_signatures.index_mut(a).get_explicit_types(t.p());
                    t.live()
                },
                self.parameter_types
            ));
            t_3.live()
        })
        .strictly_better_than({
            *t_4.p().m() = rt::ok!(ParameterDifference::new(
                {
                    self.overload_signatures.index_mut(b).get_explicit_types(t_2.p());
                    t_2.live()
                },
                self.parameter_types
            ));
            t_4.live()
        })
    }
}

impl ImplementationVisitor {
    pub unsafe fn lookup_callable(
        &self,
        name: Ptr<QualifiedName>,
        declaration_container: Ptr<vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>>,
        arguments: Ptr<Arguments>,
        specialization_types: Ptr<TypeVector>,
    ) -> Ptr<Callable> {
        rt::temp!(t, TypeVector);
        rt::ok!(self.lookup_callable_declaration_container_declarable(
            name,
            declaration_container,
            {
                arguments.parameters.compute_type_vector(t.p());
                t.live()
            },
            arguments.labels.p(),
            specialization_types,
            false
        ))
    }

    pub unsafe fn lookup_method(
        &self,
        name: Ptr<string>,
        receiver_type: Ptr<AggregateType>,
        arguments: Ptr<Arguments>,
        specialization_types: Ptr<TypeVector>,
    ) -> Ptr<Method> {
        let mut types = rt::room!(TypeVector);
        arguments.parameters.compute_type_vector(types.p());
        let _types = rt::guard(types.p());
        types.insert(__wrap_iter::<Ptr<Ptr<Type>>>::from_ptr(types.begin_mut()), Ptr::to(&mut receiver_type.cast()));
        {
            rt::temp!(t, vector<string, allocator<string>>);
            rt::temp!(t_2, string);
            rt::temp!(t_3, QualifiedName);
            rt::temp!(t_4, vector<Ptr<Method>, allocator<Ptr<Method>>>);
            Method::cast(
                rt::ok!(self.lookup_callable_declaration_container_method(
                    {
                        *t_3.p().m() = QualifiedName::with_namespace_qualification(
                            {
                                *t.p().m() = vector::new();
                                t.live()
                            },
                            {
                                *t_2.p().m() = string::new_copy(name);
                                t_2.live()
                            },
                        );
                        t_3.live()
                    },
                    {
                        rt::ok!(receiver_type.methods(t_4.p(), name));
                        t_4.live()
                    },
                    types.p(),
                    arguments.labels.p(),
                    specialization_types,
                    false
                ))
                .cast(),
            )
        }
    }

    pub unsafe fn get_common_type(&self, left: Ptr<Type>, right: Ptr<Type>) -> Ptr<Type> {
        let mut common_type: Ptr<Type> = if rt::ok!(is_assignable_from(left, right)) {
            left
        } else if rt::ok!(is_assignable_from(right, left)) {
            right
        } else {
            rt::ok!(TypeOracle::get_union_type_type(left, right))
        };
        common_type = common_type.dyn_non_constexpr_version();
        common_type
    }

    pub unsafe fn generate_copy(&self, ret: Ptr<VisitResult>, to_copy: Ptr<VisitResult>) {
        if to_copy.is_on_stack() {
            ret.construct_with_stack_range(
                to_copy.type_(),
                rt::ok!(
                    self.assembler().peek(*to_copy.stack_range(), optional_2::<Ptr<Type>>::from_value(to_copy.type_()))
                ),
            );
            return;
        }
        ret.construct_copy(to_copy);
    }

    pub unsafe fn visit_struct_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<StructExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(self.p()));
        let initializers = expr.initializers.p();
        rt::scoped!(vector<VisitResult, allocator<VisitResult>>, values = vector::<VisitResult, allocator<VisitResult>>::new());
        rt::scoped!(TypeVector, term_argument_types = TypeVector::new());
        values.reserve_5(initializers.size());
        term_argument_types.reserve_3(initializers.size());
        // Compute values and types of all initializer arguments
        for initializer in rt::each(initializers.begin_mut().__i, initializers.end_mut().__i) {
            rt::local!(value, VisitResult);
            rt::ok!(self.visit_expression(value, initializer.expression));
            let _value = rt::guard(value);
            values.push_back_copy_6(value);
            term_argument_types.push_back_move_4(value.type_());
        }
        // Compute and check struct type from given struct name and argument types
        let type_: Ptr<Type> =
            rt::ok!(TypeVisitor::compute_type_for_struct_expression(expr.type_, term_argument_types.p()));
        let struct_type: Ptr<StructType> = StructType::dynamic_cast(type_.cast());
        if !struct_type.is_null() {
            rt::ok!(self.check_initializers_wellformed(
                struct_type.name(),
                rt::ok!(struct_type.fields()),
                initializers,
                false
            ));
            // Implicitly convert values and thereby build the struct on the stack
            let struct_range: StackRange = self.assembler().top_range(0);
            let fields: Ptr<vector<Field, allocator<Field>>> = rt::ok!(struct_type.fields());
            let mut i: usize = 0;
            while i < values.size() {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    rt::ok!(self.generate_implicit_convert(t_2.p(), fields.index(i).name_and_type.type_, {
                        t.p().construct_copy(values.index_mut(i));
                        t.live()
                    }));
                    let a = t_2.live();
                    values.index_mut(i).assign_move(a);
                }
                struct_range.extend(*values.index_mut(i).stack_range());
                i += 1;
            }
            {
                rt::temp!(t, VisitResult);
                rt::ok!(stack_scope.yield_(ret, {
                    t.p().construct_with_stack_range(struct_type.cast(), struct_range);
                    t.live()
                }));
            }
        } else {
            let bitfield_struct_type: Ptr<BitFieldStructType> = BitFieldStructType::cast(type_.cast());
            // Create a zero and cast it to the desired bitfield struct type.
            rt::local!(result, VisitResult);
            result.construct(
                rt::ok!(TypeOracle::get_const_int32_type()),
                Ptr::to(&mut rt::scoped(string::with_value(c"0".p(), rt::zeroed!(allocator<i8>))).0),
            );
            let _result = rt::guard(result);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                result.assign_move({
                    rt::ok!(self.generate_implicit_convert(t_2.p(), rt::ok!(TypeOracle::get_int32_type()), {
                        t.p().construct_copy(result);
                        t.live()
                    }));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, [VisitResult; 1]);
                rt::temp!(t_3, Arguments);
                rt::temp!(t_4, TypeVector);
                rt::temp!(t_5, VisitResult);
                result.assign_move({
                    rt::ok!(self.generate_call(
                        t_5.p(),
                        {
                            *t.p().m() = string::with_value(c"Unsigned".p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_3.p().m() = Arguments {
                                parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                    ({
                                        let a = t_2.p().cast::<VisitResult>();
                                        a.construct_copy(result);
                                        t_2.live()
                                    })
                                    .raw(),
                                )),
                                labels: VectorLocalLabel::new(),
                            };
                            t_3.live()
                        },
                        {
                            *t_4.p().m() = TypeVector::new();
                            t_4.live()
                        },
                        false
                    ));
                    t_5.live()
                });
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, [VisitResult; 1]);
                rt::temp!(t_3, Arguments);
                let mut t_4 = rt::room!([Ptr<Type>; 1]);
                rt::temp!(t_5, TypeVector);
                rt::temp!(t_6, VisitResult);
                result.assign_move({
                    rt::ok!(self.generate_call(
                        t_6.p(),
                        {
                            *t.p().m() = string::with_value(c"%RawDownCast".p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_3.p().m() = Arguments {
                                parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                    ({
                                        let a = t_2.p().cast::<VisitResult>();
                                        a.construct_copy(result);
                                        t_2.live()
                                    })
                                    .raw(),
                                )),
                                labels: VectorLocalLabel::new(),
                            };
                            t_3.live()
                        },
                        {
                            *t_5.p().m() = TypeVector::from_initializer_list_ptr(initializer_list::<Ptr<Type>>::of({
                                t_4 = [bitfield_struct_type.cast()];
                                t_4.p().raw()
                            }));
                            t_5.live()
                        },
                        false
                    ));
                    t_6.live()
                });
            }
            // Set each field in the result. If these fields are constexpr, then all of
            // this initialization will end up reduced to a single value during TurboFan
            // optimization.
            let mut initialized_bits: usize = 0;
            let mut i: usize = 0;
            while i < values.size() {
                {
                    rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    position_scope.construct(initializers.index_mut(i).name.pos.p());
                    let _position_scope = rt::guard(position_scope);
                    let field: Ptr<BitField> =
                        rt::ok!(bitfield_struct_type.lookup_field(initializers.index_mut(i).name.value.p()));
                    let mask: usize = (!0usize)
                        .wrapping_shr(64i32.wrapping_sub(field.num_bits) as u32)
                        .wrapping_shl(field.offset as u32);
                    if (initialized_bits & mask) != 0 {
                        {
                            report_error_4::<Ptr<string>, 35, _>(
                                Ptr::new(rt::literal(b"Overlapping bitfield initializer: \0")),
                                initializers.index_mut(i).name.value.p(),
                            );
                            return rt::nothing();
                        };
                    }
                    initialized_bits |= mask;
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        rt::ok!(self.generate_implicit_convert(t_2.p(), field.name_and_type.type_, {
                            t.p().construct_copy(values.index_mut(i));
                            t.live()
                        }));
                        let a = t_2.live();
                        values.index_mut(i).assign_move(a);
                    }
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        rt::temp!(t_3, VisitResult);
                        result.assign_move({
                            rt::ok!(self.generate_set_bit_field(
                                t_3.p(),
                                bitfield_struct_type.cast(),
                                field,
                                {
                                    t.p().construct_copy(result);
                                    t.live()
                                },
                                {
                                    t_2.p().construct_copy(values.index_mut(i));
                                    t_2.live()
                                },
                                /* starts_as_zero= */ true
                            ));
                            t_3.live()
                        });
                    }
                }
                i += 1;
            }
            {
                rt::temp!(t, VisitResult);
                rt::ok!(stack_scope.yield_(ret, {
                    t.p().construct_copy(result);
                    t.live()
                }));
            }
        }
    }

    pub unsafe fn generate_set_bit_field(
        &self,
        ret: Ptr<VisitResult>,
        bitfield_struct_type: Ptr<Type>,
        bitfield: Ptr<BitField>,
        bitfield_struct: Ptr<VisitResult>,
        value: Ptr<VisitResult>,
        starts_as_zero: bool,
    ) {
        {
            rt::temp!(t, VisitResult);
            rt::ok!(self.generate_copy(t.p(), bitfield_struct));
            t.live();
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(self.generate_copy(t.p(), value));
            t.live();
        }
        rt::ok!(
            self.assembler().emit(Ptr::to(
                &mut rt::scoped(Instruction::new(Ptr::to(
                    &mut rt::scoped(StoreBitFieldInstruction::new(
                        bitfield_struct_type,
                        Ptr::to(&mut rt::scoped(BitField::new_copy(bitfield)).0),
                        starts_as_zero
                    ))
                    .0
                )))
                .0
            ))
        );
        ret.construct_with_stack_range(bitfield_struct_type, self.assembler().top_range(1));
    }

    pub unsafe fn get_location_reference(&self, ret: Ptr<LocationReference>, location: Ptr<Expression>) {
        match location.kind {
            AstNodeKind::IdentifierExpression => {
                rt::ok!(self.get_location_reference_identifier_expression(ret, location.cast()));
            }
            AstNodeKind::FieldAccessExpression => {
                rt::ok!(self.get_location_reference_field_access_expression(ret, location.cast()));
            }
            AstNodeKind::ElementAccessExpression => {
                rt::ok!(self.get_location_reference_element_access_expression(ret, location.cast()));
            }
            AstNodeKind::DereferenceExpression => {
                rt::ok!(self.get_location_reference_dereference_expression(ret, location.cast()));
            }
            _ => {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, string);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        rt::ok!(self.visit_expression(t.p(), location));
                        t.live()
                    },
                    {
                        *t_2.p().m() = string::with_value(c"expression".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                );
            }
        }
    }

    pub unsafe fn get_location_reference_field_access_expression(
        &self,
        ret: Ptr<LocationReference>,
        expr: Ptr<FieldAccessExpression>,
    ) {
        {
            rt::temp!(t, LocationReference);
            rt::ok!(self.generate_field_access(
                ret,
                {
                    rt::ok!(self.get_location_reference(t.p(), expr.object));
                    t.live()
                },
                expr.field.value.p(),
                false,
                optional_3::from_value_4(expr.field.pos.p())
            ));
        }
    }

    pub unsafe fn generate_field_access(
        &self,
        ret: Ptr<LocationReference>,
        reference: Ptr<LocationReference>,
        fieldname: Ptr<string>,
        ignore_stuct_field_constness: bool,
        pos: optional_3<SourcePosition>,
    ) {
        if reference.is_variable_access() && reference.variable().type_().struct_supertype().to_bool() {
            let type_ = *(*Ptr::to(&mut reference.variable().type_().struct_supertype())).deref_move();
            let field: Ptr<Field> = rt::ok!(type_.lookup_field(fieldname));
            if GlobalContext::collect_language_server_data() && pos.base.has_value_2() {
                LanguageServerData::add_definition(*pos.deref_mut(), field.pos);
            }
            if GlobalContext::collect_kythe_data() && pos.base.has_value_2() {
                KytheData::add_class_field_use(*pos.deref_mut(), field);
            }
            if field.const_qualified {
                rt::local!(t_value, VisitResult);
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(project_struct_field(
                        t_value,
                        {
                            t.p().construct_copy(reference.variable());
                            t.live()
                        },
                        fieldname
                    ));
                }
                let _t_value = rt::guard(t_value);
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    LocationReference::temporary_with_temporary(
                        ret,
                        {
                            t.p().construct_copy(t_value);
                            t.live()
                        },
                        {
                            add_string(
                                t_3.p(),
                                {
                                    add_str_copy(t_2.p(), c"for constant field '".p(), field.name_and_type.name.p());
                                    t_2.live()
                                },
                                c"'".p(),
                            );
                            t_3.live()
                        },
                    );
                }
                return;
            } else {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    LocationReference::variable_access(
                        ret,
                        {
                            rt::ok!(project_struct_field(
                                t_2.p(),
                                {
                                    t.p().construct_copy(reference.variable());
                                    t.live()
                                },
                                fieldname
                            ));
                            t_2.live()
                        },
                        optional_2::from_nullopt_t(NULLOPT),
                    );
                }
                return;
            }
        }
        if reference.is_temporary() && reference.temporary().type_().struct_supertype().to_bool() {
            if GlobalContext::collect_language_server_data() && pos.base.has_value_2() {
                let type_ = *(*Ptr::to(&mut reference.temporary().type_().struct_supertype())).deref_move();
                let field: Ptr<Field> = rt::ok!(type_.lookup_field(fieldname));
                LanguageServerData::add_definition(*pos.deref_mut(), field.pos);
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, string);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        rt::ok!(project_struct_field(
                            t_2.p(),
                            {
                                t.p().construct_copy(reference.temporary());
                                t.live()
                            },
                            fieldname
                        ));
                        t_2.live()
                    },
                    {
                        *t_3.p().m() = string::new_copy(reference.temporary_description());
                        t_3.live()
                    },
                );
            }
            return;
        }
        let referenced_type: optional_2<Ptr<Type>> = rt::ok!(reference.referenced_type());
        if referenced_type.to_bool() {
            if (*referenced_type.deref_mut()).is_bit_field_struct_type() {
                let bitfield_struct: Ptr<BitFieldStructType> =
                    BitFieldStructType::cast((*referenced_type.deref_mut()).cast());
                let field: Ptr<BitField> = rt::ok!(bitfield_struct.lookup_field(fieldname));
                LocationReference::bit_field_access(
                    ret,
                    reference,
                    Ptr::to(&mut rt::scoped(BitField::new_copy(field)).0),
                );
                return;
            }
            let type_wrapped_in_smi: optional_2<Ptr<Type>> =
                Type::match_unary_generic(*referenced_type.deref_mut(), rt::ok!(TypeOracle::get_smi_tagged_generic()));
            if type_wrapped_in_smi.to_bool() {
                let bitfield_struct: Ptr<BitFieldStructType> =
                    BitFieldStructType::dynamic_cast((*type_wrapped_in_smi.deref()).cast());
                if bitfield_struct.is_null() {
                    {
                        report_error_with_2_args::<[i8; 131], _>(Ptr::new(rt::literal(b"When a value of type SmiTagged<T> is used in a field access expression, T is expected to be a bitfield struct type. Instead, T is \0")), *type_wrapped_in_smi.deref());
                        return rt::nothing();
                    };
                }
                let field: Ptr<BitField> = rt::ok!(bitfield_struct.lookup_field(fieldname));
                LocationReference::bit_field_access(
                    ret,
                    reference,
                    Ptr::to(&mut rt::scoped(BitField::new_copy(field)).0),
                );
                return;
            }
        }
        if reference.is_heap_reference() {
            rt::local!(ref_, VisitResult);
            ref_.construct_copy(reference.heap_reference());
            let _ref = rt::guard(ref_);
            let mut is_const = false;
            let generic_type: optional_2<Ptr<Type>> =
                rt::ok!(TypeOracle::match_reference_generic(ref_.type_(), is_const.p()));
            if !generic_type.to_bool() {
                {
                    rt::temp!(t, string);
                    {
                        report_error_4::<string, 115, string>(Ptr::new(rt::literal(b"Left-hand side of field access expression is marked as a reference but is not of type Reference<...>. Found type: \0")), {
                        rt::ok!(ref_.type_().to_string(t.p()));
                        t.live()
                    });
                        return rt::nothing();
                    }
                }
            }
            let struct_type: optional_2<Ptr<StructType>> = (*generic_type.deref_mut()).struct_supertype();
            if struct_type.to_bool() {
                let field: Ptr<Field> = rt::ok!((*struct_type.deref_mut()).lookup_field(fieldname));
                // Update the Reference's type to refer to the field type within the
                // struct.
                ref_.set_type(rt::ok!(TypeOracle::get_reference_type(
                    field.name_and_type.type_,
                    is_const || (field.const_qualified && !ignore_stuct_field_constness)
                )));
                if !field.offset.has_value() {
                    {
                        rt::temp!(t, MessageBuilder);
                        {
                            ({
                                error_with_arg::<Ptr<[i8; 36]>, [i8; 36]>(
                                    t.p(),
                                    Ptr::new(rt::literal(b"accessing field with unknown offset\0")),
                                );
                                t.live()
                            })
                            .throw();
                            return rt::nothing();
                        }
                    }
                }
                if *field.offset.deref() != 0 {
                    // Copy the Reference struct up the stack and update the new copy's
                    // |offset| value to point to the struct field.
                    rt::scoped!(
                        ImplementationVisitorStackScope,
                        scope = ImplementationVisitorStackScope::new(self.p())
                    );
                    {
                        rt::temp!(t, VisitResult);
                        ref_.assign_move({
                            rt::ok!(self.generate_copy(t.p(), ref_));
                            t.live()
                        });
                    }
                    rt::local!(ref_offset, VisitResult);
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, string);
                        rt::ok!(project_struct_field(
                            ref_offset,
                            {
                                t.p().construct_copy(ref_);
                                t.live()
                            },
                            {
                                *t_2.p().m() = string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>));
                                t_2.live()
                            }
                        ));
                    }
                    let _ref_offset = rt::guard(ref_offset);
                    rt::local!(struct_offset, VisitResult);
                    {
                        rt::temp!(t, string);
                        struct_offset.construct(rt::ok!(TypeOracle::get_int_ptr_type()).dyn_constexpr_version(), {
                            to_string_usize(t.p().raw(), *field.offset.deref());
                            t.live()
                        });
                    }
                    let _struct_offset = rt::guard(struct_offset);
                    let mut updated_offset = rt::room!(VisitResult);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, [VisitResult; 2]);
                        rt::temp!(t_3, Arguments);
                        rt::temp!(t_4, TypeVector);
                        rt::ok!(self.generate_call(
                            updated_offset.p(),
                            {
                                *t.p().m() = string::with_value(c"+".p(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                *t_3.p().m() = Arguments {
                                    parameters: VisitResultVector::from_visit_result(
                                        initializer_list::<VisitResult>::of(
                                            ({
                                                {
                                                    let a = t_2.p().cast::<VisitResult>();
                                                    a.construct_copy(ref_offset);

                                                    a.add(1).construct_copy(struct_offset);
                                                }
                                                t_2.live()
                                            })
                                            .raw(),
                                        ),
                                    ),
                                    labels: VectorLocalLabel::new(),
                                };
                                t_3.live()
                            },
                            {
                                *t_4.p().m() = TypeVector::new();
                                t_4.live()
                            },
                            false
                        ));
                    }
                    let _updated_offset = rt::guard(updated_offset.p());
                    rt::ok!(self.assembler().poke(
                        *ref_offset.stack_range(),
                        *updated_offset.stack_range(),
                        optional_2::<Ptr<Type>>::from_value(ref_offset.type_())
                    ));
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        ref_.assign_move({
                            rt::ok!(scope.yield_(t_2.p(), {
                                t.p().construct_copy(ref_);
                                t.live()
                            }));
                            t_2.live()
                        });
                    }
                }
                {
                    rt::temp!(t, VisitResult);
                    LocationReference::heap_reference_with_heap_reference(
                        ret,
                        {
                            t.p().construct_copy(ref_);
                            t.live()
                        },
                        FieldSynchronization::None,
                    );
                }
                return;
            }
        }
        rt::local!(object_result, VisitResult);
        rt::ok!(self.generate_fetch_from_location(object_result, reference));
        let _object_result = rt::guard(object_result);
        let class_type: optional_2<Ptr<ClassType>> = object_result.type_().class_supertype();
        if class_type.to_bool() {
            // This is a hack to distinguish the situation where we want to use
            // overloaded field accessors from when we want to create a reference.
            let has_explicit_overloads: bool = {
                rt::temp!(t, string);
                rt::temp!(t_2, QualifiedName);
                rt::temp!(t_3, TypeVector);
                rt::ok!(self.test_lookup_callable(
                    {
                        *t_2.p().m() = QualifiedName::new({
                            add_str_copy(t.p(), c".".p(), fieldname);
                            t.live()
                        });
                        t_2.live()
                    },
                    {
                        *t_3.p().m() = TypeVector::from_initializer_list_ptr(initializer_list::<Ptr<Type>>::of(&[
                            object_result.type_(),
                        ]));
                        t_3.live()
                    }
                ))
            };
            if rt::ok!((*class_type.deref_mut()).has_field(fieldname)) && !has_explicit_overloads {
                let field: Ptr<Field> = rt::ok!((*class_type.deref_mut()).lookup_field(fieldname));
                if GlobalContext::collect_language_server_data() && pos.base.has_value_2() {
                    LanguageServerData::add_definition(*pos.deref_mut(), field.pos);
                }
                if GlobalContext::collect_kythe_data() {
                    KytheData::add_class_field_use(*pos.deref_mut(), field);
                }
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(self.generate_field_reference(
                        ret,
                        {
                            t.p().construct_copy(object_result);
                            t.live()
                        },
                        field,
                        *class_type.deref_mut(),
                        false
                    ));
                }
                return;
            }
        }
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, string);
            LocationReference::field_access(
                ret,
                {
                    t.p().construct_copy(object_result);
                    t.live()
                },
                {
                    *t_2.p().m() = string::new_copy(fieldname);
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn get_location_reference_element_access_expression(
        &self,
        ret: Ptr<LocationReference>,
        expr: Ptr<ElementAccessExpression>,
    ) {
        rt::local!(reference, LocationReference);
        rt::ok!(self.get_location_reference(reference, expr.array));
        let _reference = rt::guard(reference);
        rt::local!(index, VisitResult);
        rt::ok!(self.visit_expression(index, expr.index));
        let _index = rt::guard(index);
        if reference.is_heap_slice() {
            {
                rt::temp!(t, LocationReference);
                rt::temp!(t_2, VisitResult);
                rt::ok!(self.generate_reference_to_item_in_heap_slice(
                    ret,
                    {
                        t.p().construct_copy(reference);
                        t.live()
                    },
                    {
                        t_2.p().construct_copy(index);
                        t_2.live()
                    }
                ));
            }
        } else {
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                LocationReference::array_access(
                    ret,
                    {
                        rt::ok!(self.generate_fetch_from_location(t.p(), reference));
                        t.live()
                    },
                    {
                        t_2.p().construct_copy(index);
                        t_2.live()
                    },
                );
            }
        }
    }

    pub unsafe fn generate_reference_to_item_in_heap_slice(
        &self,
        ret: Ptr<LocationReference>,
        slice: Ptr<LocationReference>,
        index: Ptr<VisitResult>,
    ) {
        rt::dcheck!(slice.is_heap_slice());
        rt::scoped!(
            Arguments,
            arguments = {
                rt::temp!(t, [VisitResult; 1]);
                Arguments {
                    parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                        ({
                            let a = t.p().cast::<VisitResult>();
                            a.construct_copy(index);
                            t.live()
                        })
                        .raw(),
                    )),
                    labels: VectorLocalLabel::new(),
                }
            }
        );
        let slice_type = *(*Ptr::to(&mut slice.heap_slice().type_().struct_supertype())).deref_move();
        let method: Ptr<Method> = rt::ok!(self.lookup_method(
            Ptr::to(&mut rt::scoped(string::with_value(c"AtIndex".p(), rt::zeroed!(allocator<i8>))).0),
            slice_type.cast(),
            arguments.p(),
            Ptr::to(&mut rt::scoped(TypeVector::new()).0)
        ));
        // The reference has to be treated like a normal value when calling methods
        // on the underlying slice implementation.
        rt::local!(slice_value, LocationReference);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, string);
            LocationReference::temporary_with_temporary(
                slice_value,
                {
                    t.p().construct_copy(slice.get_visit_result());
                    t.live()
                },
                {
                    *t_2.p().m() = string::with_value(c"slice as value".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            );
        }
        let _slice_value = rt::guard(slice_value);
        {
            rt::temp!(t, OptionalLocationReference);
            rt::temp!(t_2, Arguments);
            rt::temp!(t_3, TypeVector);
            rt::temp!(t_4, VisitResult);
            LocationReference::heap_reference_with_heap_reference(
                ret,
                {
                    rt::ok!(self.generate_call_callable(
                        t_4.p(),
                        method.cast(),
                        {
                            t.p().construct_from_value(slice_value);
                            t.live()
                        },
                        {
                            *t_2.p().m() = Arguments::new_copy(arguments.p());
                            t_2.live()
                        },
                        {
                            *t_3.p().m() = TypeVector::new();
                            t_3.live()
                        },
                        false
                    ));
                    t_4.live()
                },
                FieldSynchronization::None,
            );
        }
    }

    pub unsafe fn get_location_reference_identifier_expression(
        &self,
        ret: Ptr<LocationReference>,
        expr: Ptr<IdentifierExpression>,
    ) {
        if expr.namespace_qualification.empty() {
            let value: optional_2<Ptr<Binding<LocalValue>>> = rt::ok!(self.try_lookup_local_value(expr.name.value.p()));
            if value.to_bool() {
                if GlobalContext::collect_language_server_data() {
                    LanguageServerData::add_definition(expr.name.pos, (*value.deref_mut()).declaration_position());
                }
                if GlobalContext::collect_kythe_data() {
                    if !expr.is_this() {
                        // DCHECK_EQ(expr->name->pos.end.column - expr->name->pos.start.column, expr->name->value.length());
                        KytheData::add_binding_use(expr.name.pos, *value.deref_mut());
                    }
                }
                if !expr.generic_arguments.empty() {
                    {
                        report_error_4::<Ptr<Ptr<Identifier>>, 46, _>(
                            Ptr::new(rt::literal(b"cannot have generic parameters on local name \0")),
                            expr.name.p(),
                        );
                        return rt::nothing();
                    };
                }
                rt::ok!((*value.deref_mut()).get_location_reference(ret, *value.deref_mut()));
                return;
            }
        }
        if expr.is_this() {
            {
                report_error_with_arg::<Ptr<[i8; 27]>, [i8; 27]>(Ptr::new(rt::literal(
                    b"\"this\" cannot be qualified\0",
                )));
                return rt::nothing();
            };
        }
        rt::scoped!(
            QualifiedName,
            name = QualifiedName::with_namespace_qualification(
                Ptr::to(&mut rt::scoped(vector::new_copy_3(expr.namespace_qualification.p())).0),
                Ptr::to(&mut rt::scoped(string::new_copy(expr.name.value.p())).0)
            )
        );
        let builtin: optional_2<Ptr<Builtin>> = rt::ok!(Declarations::try_lookup_builtin(name.p()));
        if builtin.to_bool() {
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::add_definition(expr.name.pos, (*builtin.deref_mut()).position());
            }
            // TODO(v8:12261): Consider collecting KytheData here.
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, string);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        rt::ok!(self.get_builtin_code(t.p(), *builtin.deref_mut()));
                        t.live()
                    },
                    {
                        add_str_copy(t_2.p(), c"builtin ".p(), expr.name.value.p());
                        t_2.live()
                    },
                );
            }
            return;
        }
        if !expr.generic_arguments.empty() {
            let generic: Ptr<GenericCallable> = rt::ok!(Declarations::lookup_unique_generic(name.p()));
            let specialization: Ptr<Callable> = {
                rt::temp!(t, SpecializationKey<GenericCallable>);
                rt::ok!(get_or_create_specialization({
                    let v = t.p();
                    v.m().generic = generic;
                    rt::ok!(TypeVisitor::compute_type_vector(v.specialized_types.p(), expr.generic_arguments.p()));
                    t.live()
                }))
            };
            let builtin: Ptr<Builtin> = Builtin::dynamic_cast(specialization.cast());
            if !builtin.is_null() {
                rt::dcheck!(!Callable::is_external(&*builtin));
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, string);
                    LocationReference::temporary_with_temporary(
                        ret,
                        {
                            rt::ok!(self.get_builtin_code(t.p(), builtin));
                            t.live()
                        },
                        {
                            add_str_copy(t_2.p(), c"builtin ".p(), expr.name.value.p());
                            t_2.live()
                        },
                    );
                }
                return;
            } else {
                {
                    report_error_4::<Ptr<string>, 48, string>(
                        Ptr::new(rt::literal(b"cannot create function pointer for non-builtin \0")),
                        generic.name(),
                    );
                    return rt::nothing();
                };
            }
        }
        let value: Ptr<Value> = rt::ok!(Declarations::lookup_value(name.p()));
        check!(value.position().source.is_valid(), c"value->Position().source.IsValid()");
        let stream = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
        if !stream.is_null() {
            stream
                .required_builtin_includes
                .insert_move_3::<__tree_node_2<SourceId>>(Ptr::to(&mut value.position().source));
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(expr.name.pos, value.name().pos);
        }
        let constant: Ptr<NamespaceConstant> = NamespaceConstant::dynamic_cast(value.cast());
        if !constant.is_null() {
            if GlobalContext::collect_kythe_data() {
                KytheData::add_constant_use(expr.name.pos, constant.cast());
            }
            if constant.type_().dyn_is_constexpr() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_3, string);
                    LocationReference::temporary_with_temporary(
                        ret,
                        {
                            t_2.p().construct(constant.type_(), {
                                add_string_copy(t.p(), constant.external_name(), c"(state_)".p());
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            add_str_copy(t_3.p(), c"namespace constant ".p(), expr.name.value.p());
                            t_3.live()
                        },
                    );
                }
                return;
            }
            rt::ok!(
                self.assembler().emit(Ptr::to(
                    &mut rt::scoped(Instruction::new(Ptr::to(
                        &mut rt::scoped(NamespaceConstantInstruction::new(constant)).0
                    )))
                    .0
                ))
            );
            let stack_range: StackRange = self.assembler().top_range(rt::ok!(lowered_slot_count(constant.type_())));
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, string);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        t.p().construct_with_stack_range(constant.type_(), stack_range);
                        t.live()
                    },
                    {
                        add_str_copy(t_2.p(), c"namespace constant ".p(), expr.name.value.p());
                        t_2.live()
                    },
                );
            }
            return;
        }
        let constant: Ptr<ExternConstant> = ExternConstant::cast(value.cast());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_constant_use(expr.name.pos, constant.cast());
        }
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            rt::temp!(t_3, VisitResult);
            rt::temp!(t_4, string);
            LocationReference::temporary_with_temporary(
                ret,
                {
                    rt::ok!(cpp_constant(
                        t_3.p(),
                        ({
                            constant.value(t.p());
                            t.live()
                        })
                        .type_(),
                        ({
                            constant.value(t_2.p());
                            t_2.live()
                        })
                        .constexpr_value()
                    ));
                    t_3.live()
                },
                {
                    add_str_copy(t_4.p(), c"extern value ".p(), expr.name.value.p());
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn get_location_reference_dereference_expression(
        &self,
        ret: Ptr<LocationReference>,
        expr: Ptr<DereferenceExpression>,
    ) {
        rt::local!(ref_, VisitResult);
        rt::ok!(self.visit_expression(ref_, expr.reference));
        let _ref = rt::guard(ref_);
        if !rt::ok!(TypeOracle::match_reference_generic(ref_.type_(), Ptr::null())).to_bool() {
            {
                rt::temp!(t, MessageBuilder);
                {
                    ({
                        rt::ok!(error_with_2_args::<[i8; 63], Type>(
                            t.p(),
                            Ptr::new(rt::literal(b"Operator * expects a reference type but found a value of type \0")),
                            ref_.type_()
                        ));
                        t.live()
                    })
                    .throw();
                    return rt::nothing();
                }
            }
        }
        {
            rt::temp!(t, VisitResult);
            LocationReference::heap_reference_with_heap_reference(
                ret,
                {
                    t.p().construct_copy(ref_);
                    t.live()
                },
                FieldSynchronization::None,
            );
        }
    }

    pub unsafe fn generate_fetch_from_location(&self, ret: Ptr<VisitResult>, reference: Ptr<LocationReference>) {
        if reference.is_temporary() {
            rt::ok!(self.generate_copy(ret, reference.temporary()));
        } else if reference.is_variable_access() {
            rt::ok!(self.generate_copy(ret, reference.variable()));
            return;
        } else if reference.is_heap_reference() {
            let referenced_type = *(*Ptr::to(&mut rt::ok!(reference.referenced_type()))).deref_move();
            if referenced_type == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
                // V8_ENABLE_UNDEFINED_DOUBLE
                {
                    rt::temp!(t, [string; 1]);
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_5, [VisitResult; 1]);
                    rt::temp!(t_6, Arguments);
                    rt::temp!(t_7, TypeVector);
                    rt::ok!(self.generate_call_qualified_name(
                        ret,
                        {
                            *t_4.p().m() = QualifiedName::with_namespace_qualification(
                                {
                                    *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            ({
                                                *t.p().m() = [string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                )];
                                                t.live()
                                            })
                                            .raw(),
                                        ),
                                    );
                                    t_2.live()
                                },
                                {
                                    *t_3.p().m() = string::with_value(
                                        c"LoadFloat64OrUndefinedOrHole".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            *t_6.p().m() = Arguments {
                                parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                    ({
                                        let a = t_5.p().cast::<VisitResult>();
                                        a.construct_copy(reference.heap_reference());
                                        t_5.live()
                                    })
                                    .raw(),
                                )),
                                labels: VectorLocalLabel::new(),
                            };
                            t_6.live()
                        },
                        {
                            *t_7.p().m() = TypeVector::new();
                            t_7.live()
                        },
                        false
                    ));
                }
                return;
            } else {
                let struct_type: optional_2<Ptr<StructType>> = referenced_type.struct_supertype();
                if struct_type.to_bool() {
                    let result_range: StackRange = self.assembler().top_range(0);
                    let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
                    for field in rt::each(range.begin().__i, range.end().__i) {
                        rt::scoped!(
                            ImplementationVisitorStackScope,
                            scope = ImplementationVisitorStackScope::new(self.p())
                        );
                        let fieldname = field.name_and_type.name.p();
                        let mut field_value = rt::room!(VisitResult);
                        {
                            rt::temp!(t, LocationReference);
                            rt::temp!(t_2, LocationReference);
                            rt::temp!(t_3, VisitResult);
                            rt::ok!(scope.yield_(field_value.p(), {
                                rt::ok!(self.generate_fetch_from_location(t_3.p(), {
                                    rt::ok!(self.generate_field_access(
                                        t_2.p(),
                                        {
                                            t.p().construct_copy(reference);
                                            t.live()
                                        },
                                        fieldname,
                                        false,
                                        optional_3::new()
                                    ));
                                    t_2.live()
                                }));
                                t_3.live()
                            }));
                        }
                        let _field_value = rt::guard(field_value.p());
                        result_range.extend(*field_value.stack_range());
                    }
                    ret.construct_with_stack_range(referenced_type, result_range);
                    return;
                } else {
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(self.generate_copy(t.p(), reference.heap_reference()));
                        t.live();
                    }
                    let sync: FieldSynchronization = reference.heap_reference_synchronization();
                    rt::ok!(
                        self.assembler().emit(Ptr::to(
                            &mut rt::scoped(Instruction::new(Ptr::to(
                                &mut rt::scoped(LoadReferenceInstruction::new(referenced_type, sync)).0
                            )))
                            .0
                        ))
                    );
                    rt::dcheck!(1 == lowered_slot_count(referenced_type));
                    ret.construct_with_stack_range(referenced_type, self.assembler().top_range(1));
                    return;
                }
            }
        } else if reference.is_bit_field_access() {
            // First fetch the bitfield struct, then get the bits out of it.
            rt::local!(bit_field_struct, VisitResult);
            rt::ok!(self.generate_fetch_from_location(bit_field_struct, reference.bit_field_struct_location()));
            let _bit_field_struct = rt::guard(bit_field_struct);
            rt::ok!(
                self.assembler().emit(Ptr::to(
                    &mut rt::scoped(Instruction::new(Ptr::to(
                        &mut rt::scoped(LoadBitFieldInstruction::new(
                            bit_field_struct.type_(),
                            Ptr::to(&mut rt::scoped(BitField::new_copy(reference.bit_field())).0)
                        ))
                        .0
                    )))
                    .0
                ))
            );
            ret.construct_with_stack_range(
                *(*Ptr::to(&mut rt::ok!(reference.referenced_type()))).deref_move(),
                self.assembler().top_range(1),
            );
            return;
        } else {
            if reference.is_heap_slice() {
                {
                    report_error_with_arg::<Ptr<[i8; 62]>, [i8; 62]>(Ptr::new(rt::literal(
                        b"fetching a value directly from an indexed field isn't allowed\0",
                    )));
                    return rt::nothing();
                };
            }
            rt::dcheck!(reference.is_call_access());
            rt::ok!(
                self.generate_call(
                    ret,
                    Ptr::to(&mut rt::scoped(string::new_copy(reference.eval_function())).0),
                    Ptr::to(
                        &mut rt::scoped(Arguments {
                            parameters: VisitResultVector::new_copy(reference.call_arguments()),
                            labels: VectorLocalLabel::new()
                        })
                        .0
                    ),
                    Ptr::to(&mut rt::scoped(TypeVector::new()).0),
                    false
                )
            );
            return;
        }
    }

    pub unsafe fn generate_assign_to_location(
        &self,
        reference: Ptr<LocationReference>,
        assignment_value: Ptr<VisitResult>,
    ) {
        if reference.is_call_access() {
            rt::scoped!(
                Arguments,
                arguments = Arguments {
                    parameters: VisitResultVector::new_copy(reference.call_arguments()),
                    labels: VectorLocalLabel::new()
                }
            );
            arguments.parameters.push_back_copy_6(assignment_value);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, Arguments);
                rt::temp!(t_3, TypeVector);
                rt::temp!(t_4, VisitResult);
                rt::ok!(self.generate_call(
                    t_4.p(),
                    {
                        *t.p().m() = string::new_copy(reference.assign_function());
                        t.live()
                    },
                    {
                        *t_2.p().m() = Arguments::new_copy(arguments.p());
                        t_2.live()
                    },
                    {
                        *t_3.p().m() = TypeVector::new();
                        t_3.live()
                    },
                    false
                ));
                t_4.live();
            }
        } else if reference.is_variable_access() {
            rt::local!(variable, VisitResult);
            variable.construct_copy(reference.variable());
            let _variable = rt::guard(variable);
            rt::local!(converted_value, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(self.generate_implicit_convert(converted_value, variable.type_(), {
                    t.p().construct_copy(assignment_value);
                    t.live()
                }));
            }
            let _converted_value = rt::guard(converted_value);
            rt::ok!(self.assembler().poke(
                *variable.stack_range(),
                *converted_value.stack_range(),
                optional_2::<Ptr<Type>>::from_value(variable.type_())
            ));
            // Local variables are detected by the existence of a binding. Assignment
            // to local variables is recorded to support lint errors.
            if reference.binding().to_bool() {
                (*(*Ptr::to(&mut reference.binding())).deref_move()).set_written();
            }
        } else if reference.is_heap_slice() {
            {
                report_error_with_arg::<Ptr<[i8; 61]>, [i8; 61]>(Ptr::new(rt::literal(
                    b"assigning a value directly to an indexed field isn't allowed\0",
                )));
                return rt::nothing();
            };
        } else if reference.is_heap_reference() {
            let referenced_type = *(*Ptr::to(&mut rt::ok!(reference.referenced_type()))).deref_move();
            if rt::ok!(reference.is_const()) {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        ({
                            rt::ok!(error_with_2_args::<[i8; 38], _>(
                                t.p(),
                                Ptr::new(rt::literal(b"cannot assign to const value of type \0")),
                                referenced_type
                            ));
                            t.live()
                        })
                        .throw();
                        return rt::nothing();
                    }
                }
            }
            if referenced_type == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
                // V8_ENABLE_UNDEFINED_DOUBLE
                {
                    rt::temp!(t, [string; 1]);
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_5, [VisitResult; 2]);
                    rt::temp!(t_6, Arguments);
                    rt::temp!(t_8, TypeVector);
                    rt::temp!(t_7, VisitResult);
                    rt::ok!(self.generate_call_qualified_name(
                        t_7.p(),
                        {
                            *t_4.p().m() = QualifiedName::with_namespace_qualification(
                                {
                                    *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            ({
                                                *t.p().m() = [string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                )];
                                                t.live()
                                            })
                                            .raw(),
                                        ),
                                    );
                                    t_2.live()
                                },
                                {
                                    *t_3.p().m() = string::with_value(
                                        c"StoreFloat64OrUndefinedOrHole".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            *t_6.p().m() = Arguments {
                                parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                    ({
                                        {
                                            let a = t_5.p().cast::<VisitResult>();
                                            a.construct_copy(reference.heap_reference());

                                            a.add(1).construct_copy(assignment_value);
                                        }
                                        t_5.live()
                                    })
                                    .raw(),
                                )),
                                labels: VectorLocalLabel::new(),
                            };
                            t_6.live()
                        },
                        {
                            *t_8.p().m() = TypeVector::new();
                            t_8.live()
                        },
                        false
                    ));
                    t_7.live();
                }
            } else {
                let struct_type: optional_2<Ptr<StructType>> = referenced_type.struct_supertype();
                if struct_type.to_bool() {
                    if !assignment_value.type_().dyn_is_subtype_of(referenced_type) {
                        {
                            report_error_type::<18, _, 21>(
                                Ptr::new(rt::literal(b"Cannot assign to \0")),
                                referenced_type,
                                Ptr::new(rt::literal(b" with value of type \0")),
                                assignment_value.type_(),
                            );
                            return rt::nothing();
                        };
                    }
                    let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
                    for field in rt::each(range.begin().__i, range.end().__i) {
                        let fieldname = field.name_and_type.name.p();
                        // Allow assignment of structs even if they contain const fields.
                        // Const on struct fields just disallows direct writes to them.
                        let ignore_stuct_field_constness = true;
                        {
                            rt::temp!(t, LocationReference);
                            rt::temp!(t_2, LocationReference);
                            rt::temp!(t_3, VisitResult);
                            rt::temp!(t_4, VisitResult);
                            rt::ok!(self.generate_assign_to_location(
                                {
                                    rt::ok!(self.generate_field_access(
                                        t_2.p(),
                                        {
                                            t.p().construct_copy(reference);
                                            t.live()
                                        },
                                        fieldname,
                                        ignore_stuct_field_constness,
                                        optional_3::new()
                                    ));
                                    t_2.live()
                                },
                                {
                                    rt::ok!(project_struct_field(
                                        t_4.p(),
                                        {
                                            t_3.p().construct_copy(assignment_value);
                                            t_3.live()
                                        },
                                        fieldname
                                    ));
                                    t_4.live()
                                }
                            ));
                        }
                    }
                } else {
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(self.generate_copy(t.p(), reference.heap_reference()));
                        t.live();
                    }
                    rt::local!(converted_assignment_value, VisitResult);
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(self.generate_implicit_convert(converted_assignment_value, referenced_type, {
                            t.p().construct_copy(assignment_value);
                            t.live()
                        }));
                    }
                    let _converted_assignment_value = rt::guard(converted_assignment_value);
                    if referenced_type == rt::ok!(TypeOracle::get_float64_type()) {
                        let mut silenced_float_value = rt::room!(VisitResult);
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, [VisitResult; 1]);
                            rt::temp!(t_3, Arguments);
                            rt::temp!(t_4, TypeVector);
                            rt::ok!(self.generate_call(
                                silenced_float_value.p(),
                                {
                                    *t.p().m() =
                                        string::with_value(c"Float64SilenceNaN".p(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                },
                                {
                                    *t_3.p().m() = Arguments {
                                        parameters: VisitResultVector::from_visit_result(
                                            initializer_list::<VisitResult>::of(
                                                ({
                                                    let a = t_2.p().cast::<VisitResult>();
                                                    a.construct_copy(assignment_value);
                                                    t_2.live()
                                                })
                                                .raw(),
                                            ),
                                        ),
                                        labels: VectorLocalLabel::new(),
                                    };
                                    t_3.live()
                                },
                                {
                                    *t_4.p().m() = TypeVector::new();
                                    t_4.live()
                                },
                                false
                            ));
                        }
                        let _silenced_float_value = rt::guard(silenced_float_value.p());
                        rt::ok!(self.assembler().poke(
                            *converted_assignment_value.stack_range(),
                            *silenced_float_value.stack_range(),
                            optional_2::from_value_2(referenced_type)
                        ));
                    }
                    rt::ok!(
                        self.assembler().emit(Ptr::to(
                            &mut rt::scoped(Instruction::new(Ptr::to(
                                &mut rt::scoped(StoreReferenceInstruction::new(referenced_type)).0
                            )))
                            .0
                        ))
                    );
                }
            }
        } else if reference.is_bit_field_access() {
            // First fetch the bitfield struct, then set the updated bits, then store
            // it back to where we found it.
            rt::local!(bit_field_struct, VisitResult);
            rt::ok!(self.generate_fetch_from_location(bit_field_struct, reference.bit_field_struct_location()));
            let _bit_field_struct = rt::guard(bit_field_struct);
            rt::local!(converted_value, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(self.generate_implicit_convert(
                    converted_value,
                    *(*Ptr::to(&mut rt::ok!(reference.referenced_type()))).deref_move(),
                    {
                        t.p().construct_copy(assignment_value);
                        t.live()
                    }
                ));
            }
            let _converted_value = rt::guard(converted_value);
            rt::local!(updated_bit_field_struct, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::ok!(self.generate_set_bit_field(
                    updated_bit_field_struct,
                    bit_field_struct.type_(),
                    reference.bit_field(),
                    {
                        t.p().construct_copy(bit_field_struct);
                        t.live()
                    },
                    {
                        t_2.p().construct_copy(converted_value);
                        t_2.live()
                    },
                    false
                ));
            }
            let _updated_bit_field_struct = rt::guard(updated_bit_field_struct);
            rt::ok!(self.generate_assign_to_location(reference.bit_field_struct_location(), updated_bit_field_struct));
        } else {
            rt::dcheck!(reference.is_temporary());
            {
                report_error_4::<Ptr<string>, 43, string>(
                    Ptr::new(rt::literal(b"cannot assign to const-bound or temporary \0")),
                    reference.temporary_description(),
                );
                return rt::nothing();
            };
        }
    }

    pub unsafe fn generate_pointer_call(
        &self,
        ret: Ptr<VisitResult>,
        callee: Ptr<Expression>,
        arguments: Ptr<Arguments>,
        is_tailcall: bool,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        let mut parameter_types = rt::room!(TypeVector);
        arguments.parameters.compute_type_vector(parameter_types.p());
        let _parameter_types = rt::guard(parameter_types.p());
        rt::local!(callee_result, VisitResult);
        rt::ok!(self.visit_expression(callee_result, callee));
        let _callee_result = rt::guard(callee_result);
        if !callee_result.type_().is_builtin_pointer_type() {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            rt::ok!(print_type(
                print_str(
                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"Expected a function pointer type but found ".p()
                ),
                callee_result.type_()
            ));
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let type_: Ptr<BuiltinPointerType> = BuiltinPointerType::cast(callee_result.type_().cast());
        if type_.parameter_types().size() != parameter_types.size() {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                rt::ok!(print_type(
                                    print_str(
                                        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"parameter count mismatch calling function pointer with Type: ".p()
                                    ),
                                    type_.cast()
                                )),
                                c" - expected ".p(),
                            ),
                            {
                                to_string_usize(t.p().raw(), type_.parameter_types().size());
                                t.live()
                            },
                        ),
                        c", found ".p(),
                    ),
                    {
                        to_string_usize(t_2.p().raw(), parameter_types.size());
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        rt::scoped!(
            ParameterTypes,
            types = ParameterTypes { types: TypeVector::new_copy_2(type_.parameter_types()), var_args: false }
        );
        rt::local!(sig, Signature);
        sig.construct();
        let _sig = rt::guard(sig);
        sig.parameter_types.assign(types.p());
        if !rt::ok!(is_compatible_signature(sig, parameter_types.p(), 0)) {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            print_str(
                rt::ok!(print_type_vector(
                    print_str(
                        rt::ok!(print_type_vector(
                            print_str(
                                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"parameters do not match function pointer signature. Expected: (".p()
                            ),
                            type_.parameter_types()
                        )),
                        c") but got: (".p()
                    ),
                    parameter_types.p()
                )),
                c")".p(),
            );
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        stream.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        {
            rt::temp!(t, VisitResult);
            callee_result.assign_move({
                rt::ok!(self.generate_copy(t.p(), callee_result));
                t.live()
            });
        }
        let arg_range: StackRange = self.assembler().top_range(0);
        let mut current: usize = 0;
        while current < arguments.parameters.size() {
            let to_type = *type_.parameter_types().index(current);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                arg_range.extend(
                    *({
                        rt::ok!(self.generate_implicit_convert(t_2.p(), to_type, {
                            t.p().construct_copy(arguments.parameters.index(current));
                            t.live()
                        }));
                        t_2.live()
                    })
                    .stack_range(),
                );
            }
            current += 1;
        }
        rt::ok!(
            self.assembler().emit(Ptr::to(
                &mut rt::scoped(Instruction::new(Ptr::to(
                    &mut rt::scoped(CallBuiltinPointerInstruction::new(is_tailcall, type_, arg_range.size())).0
                )))
                .0
            ))
        );
        if is_tailcall {
            rt::ok!(VisitResult::never_result(ret));
            return;
        }
        rt::dcheck!(1 == lowered_slot_count(type_.return_type()));
        {
            rt::temp!(t, VisitResult);
            rt::ok!(scope.yield_(ret, {
                t.p().construct_with_stack_range(type_.return_type(), self.assembler().top_range(1));
                t.live()
            }));
        }
    }

    pub unsafe fn add_call_parameter(
        &self,
        callable: Ptr<Callable>,
        parameter: Ptr<VisitResult>,
        parameter_type: Ptr<Type>,
        converted_arguments: Ptr<vector<VisitResult, allocator<VisitResult>>>,
        argument_range: Ptr<StackRange>,
        constexpr_arguments: Ptr<vector<string, allocator<string>>>,
        inline_macro: bool,
    ) {
        rt::scoped!(VisitResult, converted = VisitResult::new());
        if converted_arguments.size() < callable.signature().implicit_count && parameter.type_().is_top_type() {
            {
                rt::temp!(t, VisitResult);
                converted.assign_move({
                    rt::ok!(self.generate_copy(t.p(), parameter));
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                converted.assign_move({
                    rt::ok!(self.generate_implicit_convert(t_2.p(), parameter_type, {
                        t.p().construct_copy(parameter);
                        t.live()
                    }));
                    t_2.live()
                });
            }
        }
        converted_arguments.push_back_copy_6(converted.p());
        if !inline_macro {
            if converted.is_on_stack() {
                argument_range.extend(*converted.stack_range());
            } else {
                constexpr_arguments.push_back_copy_5(converted.constexpr_value());
            }
        }
    }
}

pub unsafe fn get_class_instance_type_range(ret: Ptr<pair<string, string>>, class_type: Ptr<ClassType>) {
    *ret.m() = pair::new();
    let _result = rt::guard(ret);
    if class_type.instance_type_range().to_bool_2() {
        // Emit the named FIRST_/LAST_ range markers rather than the integer
        // literals Torque computed at codegen time. After the metagen cutover
        // the IT values come from tools/metagen/, not from Torque, so any
        // literal here would be stale. Always use the range form, never the
        // bare _TYPE symbol: whether a class covers one instance type or a
        // range is also metagen's call (its C++-derived hierarchy can have
        // subclasses Torque doesn't know about), and DownCastForTorqueClass
        // decides equality-check vs range-check from these constants at C++
        // compile time. Both generators emit FIRST_/LAST_ markers for every
        // class, aliasing the sole value for single-instance-type classes.
        let mut type_name = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string(
                type_name.p(),
                {
                    capify_string_with_underscores(t.p(), class_type.name());
                    t.live()
                },
                c"_TYPE".p(),
            );
        }
        let _type_name = rt::guard(type_name.p());
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_2, pair<string, string>);
            ret.assign_move_string_basic_string({
                make_pair_2::<string, string, string, string, Ptr<string>>(
                    t_2.p(),
                    {
                        add_string(
                            t_3.p(),
                            {
                                add_str_copy(t.p(), c"static_cast<InstanceType>(FIRST_".p(), type_name.p());
                                t.live()
                            },
                            c")".p(),
                        );
                        t_3.live()
                    },
                    {
                        add_string(
                            t_5.p(),
                            {
                                add_str_copy(t_4.p(), c"static_cast<InstanceType>(LAST_".p(), type_name.p());
                                t_4.live()
                            },
                            c")".p(),
                        );
                        t_5.live()
                    },
                );
                t_2.live()
            });
        }
    } else {
        {
            report_error_with_arg::<Ptr<[i8; 107]>, [i8; 107]>(Ptr::new(rt::literal(b"%Min/MaxInstanceType must take a class type that is either a string or has a generated instance type range\0")));
            return rt::nothing();
        };
    }
    core::mem::forget(_result);
}

impl ImplementationVisitor {
    pub unsafe fn generate_call_callable(
        &self,
        ret: Ptr<VisitResult>,
        callable: Ptr<Callable>,
        this_reference: Ptr<OptionalLocationReference>,
        arguments: Ptr<Arguments>,
        specialization_types: Ptr<TypeVector>,
        is_tailcall: bool,
    ) {
        check!(callable.position().source.is_valid(), c"callable->Position().source.IsValid()");
        let stream = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
        if !stream.is_null() {
            stream
                .required_builtin_includes
                .insert_move_3::<__tree_node_2<SourceId>>(Ptr::to(&mut callable.position().source));
        }
        let return_type = callable.signature().return_type;
        if is_tailcall {
            let builtin: Ptr<Builtin> =
                Builtin::dynamic_cast((*ContextualVariable::<CurrentCallable, Ptr<Callable>>::get()).cast());
            if !builtin.is_null() {
                let outer_return_type = builtin.signature().return_type;
                if !return_type.dyn_is_subtype_of(outer_return_type) {
                    {
                        rt::temp!(t, MessageBuilder);
                        rt::ok!(error_i8_3::<36, _, 29, _>(
                            t.p(),
                            Ptr::new(rt::literal(b"Cannot tailcall, type of result is \0")),
                            return_type,
                            Ptr::new(rt::literal(b" but should be a subtype of \0")),
                            outer_return_type,
                            Ptr::new(rt::literal(b".\0"))
                        ));
                        t.live();
                    }
                }
            } else {
                {
                    rt::temp!(t, MessageBuilder);
                    error_with_arg::<Ptr<[i8; 42]>, [i8; 42]>(
                        t.p(),
                        Ptr::new(rt::literal(b"Tail calls are only allowed from builtins\0")),
                    );
                    t.live();
                }
            }
        }
        let mut inline_macro: bool = callable.dyn_should_be_inlined(self.output_type);
        rt::scoped!(vector<VisitResult, allocator<VisitResult>>, implicit_arguments = vector::<VisitResult, allocator<VisitResult>>::new());
        let mut i: usize = 0;
        while i < callable.signature().implicit_count {
            {
                rt::scoped!(
                    string,
                    implicit_name = string::new_copy((*callable.signature().parameter_names.index(i)).value.p())
                );
                let val: optional_2<Ptr<Binding<LocalValue>>> = rt::ok!(self.try_lookup_local_value(implicit_name.p()));
                if val.to_bool() {
                    {
                        rt::temp!(t, LocationReference);
                        rt::temp!(t_2, VisitResult);
                        implicit_arguments.push_back_move_5({
                            rt::ok!(self.generate_fetch_from_location(t_2.p(), {
                                rt::ok!((*val.deref_mut()).get_location_reference(t.p(), *val.deref_mut()));
                                t.live()
                            }));
                            t_2.live()
                        });
                    }
                } else {
                    rt::local!(unititialized, VisitResult);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        rt::temp!(t_6, string);
                        rt::temp!(t_5, string);
                        VisitResult::top_type_result(
                            unititialized,
                            {
                                add_string_string(
                                    t_5.p(),
                                    {
                                        add_string(
                                            t_4.p(),
                                            {
                                                add_string_string_copy(
                                                    t_3.p(),
                                                    {
                                                        add_string(
                                                            t_2.p(),
                                                            {
                                                                add_str_copy(
                                                                    t.p(),
                                                                    c"implicit parameter '".p(),
                                                                    implicit_name.p(),
                                                                );
                                                                t.live()
                                                            },
                                                            c"' is not defined when invoking ".p(),
                                                        );
                                                        t_2.live()
                                                    },
                                                    callable.readable_name(),
                                                );
                                                t_3.live()
                                            },
                                            c" at ".p(),
                                        );
                                        t_4.live()
                                    },
                                    {
                                        position_as_string(
                                            t_6.p(),
                                            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
                                        );
                                        t_6.live()
                                    },
                                );
                                t_5.live()
                            },
                            *callable.signature().parameter_types.types.index(i),
                        );
                    }
                    let _unititialized = rt::guard(unititialized);
                    implicit_arguments.push_back_copy_6(unititialized);
                }
                let type_: Ptr<Type> = implicit_arguments.back_mut().type_();
                let top_type: Ptr<TopType> = TopType::dynamic_cast(type_.cast());
                if !top_type.is_null() {
                    if !callable.is_macro() || callable.is_external() {
                        {
                            rt::temp!(t, string);
                            {
                                report_error_4::<string, 84, string>(Ptr::new(rt::literal(b"unititialized implicit parameters can only be passed to Torque-defined macros: the \0")), {
                                top_type.reason(t.p());
                                t.live()
                            });
                                return rt::nothing();
                            }
                        }
                    }
                    inline_macro = true;
                }
            }
            i += 1;
        }
        rt::scoped!(vector<VisitResult, allocator<VisitResult>>, converted_arguments = vector::<VisitResult, allocator<VisitResult>>::new());
        let mut argument_range: StackRange = self.assembler().top_range(0);
        rt::scoped!(vector<string, allocator<string>>, constexpr_arguments = vector::<string, allocator<string>>::new());
        let mut current: usize = 0;
        while current < callable.signature().implicit_count {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(self.add_call_parameter(
                    callable,
                    {
                        t.p().construct_copy(implicit_arguments.index_mut(current));
                        t.live()
                    },
                    *callable.signature().parameter_types.types.index(current),
                    converted_arguments.p(),
                    argument_range.p(),
                    constexpr_arguments.p(),
                    inline_macro
                ));
            }
            current += 1;
        }
        if this_reference.to_bool_2() {
            rt::dcheck!(Declarable::is_method(&*callable));
            let method: Ptr<Method> = Method::cast(callable.cast());
            // By now, the this reference should either be a variable, a temporary or
            // a Slice. In either case the fetch of the VisitResult should succeed.
            rt::local!(this_value, VisitResult);
            this_value.construct_copy(this_reference.arrow_mut().get_visit_result());
            let _this_value = rt::guard(this_value);
            if inline_macro {
                if !this_value.type_().dyn_is_subtype_of(method.aggregate_type().cast()) {
                    {
                        report_error_type::<37, AggregateType, 20>(
                            Ptr::new(rt::literal(b"this parameter must be a subtype of \0")),
                            method.aggregate_type(),
                            Ptr::new(rt::literal(b" but it is of type \0")),
                            this_value.type_(),
                        );
                        return rt::nothing();
                    };
                }
            } else {
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(self.add_call_parameter(
                        callable,
                        {
                            t.p().construct_copy(this_value);
                            t.live()
                        },
                        method.aggregate_type().cast(),
                        converted_arguments.p(),
                        argument_range.p(),
                        constexpr_arguments.p(),
                        inline_macro
                    ));
                }
            }
            current = current.wrapping_add(1);
        }
        {
            for arg in rt::each(arguments.parameters.begin_mut().__i, arguments.parameters.end_mut().__i) {
                let to_type: Ptr<Type> = if current >= callable.signature().types().size() {
                    rt::ok!(TypeOracle::get_object_type())
                } else {
                    *callable.signature().types().index({
                        let v = current;
                        current += 1;
                        v
                    })
                };
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(self.add_call_parameter(
                        callable,
                        {
                            t.p().construct_copy(arg);
                            t.live()
                        },
                        to_type,
                        converted_arguments.p(),
                        argument_range.p(),
                        constexpr_arguments.p(),
                        inline_macro
                    ));
                }
            }
        }
        let label_count: usize = callable.signature().labels.size();
        if label_count != arguments.labels.size() {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"unexpected number of otherwise labels for ".p(),
                                        ),
                                        callable.readable_name(),
                                    ),
                                    c" (expected ".p(),
                                ),
                                {
                                    to_string_usize(t.p().raw(), label_count);
                                    t.live()
                                },
                            ),
                            c" found ".p(),
                        ),
                        {
                            to_string_usize(t_2.p().raw(), arguments.labels.size());
                            t_2.live()
                        },
                    ),
                    c")".p(),
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if callable.is_transitioning() {
            if !(*ContextualVariable::<CurrentCallable, Ptr<Callable>>::get()).is_transitioning() {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                rt::ok!(print_callable(
                    print_str(
                        rt::ok!(print_callable(
                            s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            *ContextualVariable::<CurrentCallable, Ptr<Callable>>::get()
                        )),
                        c" isn't marked transitioning but calls the transitioning ".p()
                    ),
                    callable
                ));
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            s.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        }
        let builtin: Ptr<Builtin> = Builtin::dynamic_cast(callable.cast());
        if !builtin.is_null() {
            let catch_block: optional_2<Ptr<Block>> = rt::ok!(self.get_catch_block());
            rt::ok!(
                self.assembler().emit(Ptr::to(
                    &mut rt::scoped(Instruction::new(Ptr::to(
                        &mut rt::scoped(CallBuiltinInstruction::new(
                            is_tailcall,
                            builtin,
                            argument_range.size(),
                            catch_block
                        ))
                        .0
                    )))
                    .0
                ))
            );
            rt::ok!(self.generate_catch_block(catch_block));
            if is_tailcall {
                rt::ok!(VisitResult::never_result(ret));
            } else if return_type.is_never() {
                rt::ok!(
                    self.assembler().emit(Ptr::to(
                        &mut rt::scoped(Instruction::new(Ptr::to(
                            &mut rt::scoped(AbortInstruction::new(
                                AbortInstructionKind::Unreachable,
                                Ptr::to(
                                    &mut rt::scoped(string::with_value(
                                        Ptr::new(rt::EMPTY.as_ptr()),
                                        rt::zeroed!(allocator<i8>)
                                    ))
                                    .0
                                )
                            ))
                            .0
                        )))
                        .0
                    ))
                );
                rt::ok!(VisitResult::never_result(ret));
                return;
            } else {
                let mut slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                if builtin.is_stub() {
                    if slot_count < 1 || slot_count > 2 {
                        {
                            report_error_4::<Ptr<usize>, 79, _>(
                                Ptr::new(rt::literal(
                                    b"Builtin with stub linkage is expected to return one or two values but returns \0",
                                )),
                                slot_count.p(),
                            );
                            return rt::nothing();
                        };
                    }
                } else if slot_count != 1 {
                    {
                        report_error_4::<Ptr<usize>, 69, _>(
                            Ptr::new(rt::literal(
                                b"Builtin with JS linkage is expected to return one value but returns \0",
                            )),
                            slot_count.p(),
                        );
                        return rt::nothing();
                    };
                }
                ret.construct_with_stack_range(return_type, self.assembler().top_range(slot_count));
                return;
            }
        } else {
            let macro_: Ptr<Macro> = Macro::dynamic_cast(callable.cast());
            if !macro_.is_null() {
                if is_tailcall {
                    {
                        report_error_with_arg::<Ptr<[i8; 24]>, [i8; 24]>(Ptr::new(rt::literal(
                            b"can't tail call a macro\0",
                        )));
                        return rt::nothing();
                    };
                }
                macro_.set_used();
                // If we're currently generating a C++ macro and it's calling another macro,
                // then we need to make sure that we also generate C++ code for the called
                // macro within the same -inl.inc file.
                if matches!(self.output_type, OutputType::CCDebug) && !inline_macro {
                    let torque_macro: Ptr<TorqueMacro> = TorqueMacro::dynamic_cast_mut(macro_.cast());
                    if !torque_macro.is_null() {
                        let streams = *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get();
                        let file: SourceId = if !streams.is_null() { streams.file } else { SourceId::invalid() };
                        GlobalContext::ensure_in_cc_debug_output_list(torque_macro, file);
                    }
                }
                // TODO(torque-builder): Consider a function builder here.
                if return_type.dyn_is_constexpr() {
                    // DCHECK_EQ(0, arguments.labels.size());
                    rt::local!(result, stringstream);
                    result.construct();
                    let _result = rt::guard(result);
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"(".p());
                    let mut first = true;
                    {
                        match self.output_type {
                            OutputType::CSA => {
                                if GlobalContext::output_rust() {
                                    {
                                        rt::temp!(t, string);
                                        print_str(
                                            print_string(
                                                result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                                {
                                                    rt::ok!(RustGenerator::macro_name(t.p(), macro_));
                                                    t.live()
                                                },
                                            ),
                                            c"(state_".p(),
                                        );
                                    }
                                    first = false;
                                } else {
                                    let extern_macro: Ptr<ExternMacro> = ExternMacro::dynamic_cast_mut(macro_.cast());
                                    if !extern_macro.is_null() {
                                        print_str(
                                            print_string(
                                                print_str(
                                                    print_string(
                                                        result
                                                            .cast::<u8>()
                                                            .add(offset_of!(stringstream, vptr_16))
                                                            .cast(),
                                                        extern_macro.external_assembler_name(),
                                                    ),
                                                    c"(state_).".p(),
                                                ),
                                                extern_macro.external_name(),
                                            ),
                                            c"(".p(),
                                        );
                                    } else {
                                        print_str(
                                            print_string(
                                                result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                                macro_.external_name(),
                                            ),
                                            c"(state_".p(),
                                        );
                                        first = false;
                                    }
                                }
                            }
                            OutputType::CCDebug => {
                                let extern_macro: Ptr<ExternMacro> = ExternMacro::dynamic_cast_mut(macro_.cast());
                                {
                                    rt::check!(!extern_macro.is_null(), v8_fatal, c"(extern_macro) != nullptr");
                                }
                                {
                                    rt::temp!(t, string);
                                    print_str(
                                        print_string(
                                            result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            {
                                                extern_macro.cc_debug_name(t.p());
                                                t.live()
                                            },
                                        ),
                                        c"(accessor".p(),
                                    );
                                }
                                first = false;
                            }
                        }
                    }
                    {
                        for arg in rt::each(converted_arguments.begin_mut().__i, converted_arguments.end_mut().__i) {
                            rt::dcheck!(!arg.is_on_stack());
                            if !first {
                                print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                            }
                            first = false;
                            print_string(
                                result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                arg.constexpr_value(),
                            );
                        }
                    }
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"))".p());
                    {
                        rt::temp!(t, string);
                        ret.construct(return_type, {
                            result.str(t.p());
                            t.live()
                        });
                    }
                } else if inline_macro {
                    rt::scoped!(
                        vector<Ptr<Block>, allocator<Ptr<Block>>>,
                        label_blocks = vector::<Ptr<Block>, allocator<Ptr<Block>>>::new()
                    );
                    label_blocks.reserve_3(arguments.labels.size());
                    for label in rt::values(arguments.labels.begin_mut().__i, arguments.labels.end_mut().__i) {
                        label_blocks.push_back_copy_4(label.block);
                    }
                    {
                        rt::temp!(t, OptionalLocationReference);
                        rt::ok!(self.inline_macro(
                            ret,
                            macro_,
                            {
                                t.p().construct_copy_location_reference(this_reference);
                                t.live()
                            },
                            converted_arguments.p(),
                            label_blocks.p()
                        ));
                    }
                    return;
                } else if arguments.labels.empty() && return_type != rt::ok!(TypeOracle::get_never_type()) {
                    let catch_block: optional_2<Ptr<Block>> = rt::ok!(self.get_catch_block());
                    rt::ok!(
                        self.assembler().emit(Ptr::to(
                            &mut rt::scoped(Instruction::new(Ptr::to(
                                &mut rt::scoped(CallCsaMacroInstruction::new(
                                    macro_,
                                    Ptr::to(&mut rt::scoped(vector::new_move(constexpr_arguments.p())).0),
                                    catch_block
                                ))
                                .0
                            )))
                            .0
                        ))
                    );
                    rt::ok!(self.generate_catch_block(catch_block));
                    let return_slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                    ret.construct_with_stack_range(return_type, self.assembler().top_range(return_slot_count));
                    return;
                } else {
                    let mut return_continuation: optional_2<Ptr<Block>> = optional_2::<Ptr<Block>>::new();
                    if return_type != rt::ok!(TypeOracle::get_never_type()) {
                        return_continuation = optional_2::<Ptr<Block>>::from_value(
                            self.assembler().new_block(
                                Ptr::to(
                                    &mut rt::scoped(
                                        optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT),
                                    )
                                    .0,
                                ),
                                false,
                            ),
                        );
                    }
                    rt::scoped!(
                        vector<Ptr<Block>, allocator<Ptr<Block>>>,
                        label_blocks = vector::<Ptr<Block>, allocator<Ptr<Block>>>::new()
                    );
                    for _ in 0..label_count {
                        label_blocks.push_back_move_4(
                            self.assembler().new_block(
                                Ptr::to(
                                    &mut rt::scoped(
                                        optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT),
                                    )
                                    .0,
                                ),
                                false,
                            ),
                        );
                    }
                    let catch_block: optional_2<Ptr<Block>> = rt::ok!(self.get_catch_block());
                    rt::ok!(
                        self.assembler().emit(Ptr::to(
                            &mut rt::scoped(Instruction::new(Ptr::to(
                                &mut rt::scoped(CallCsaMacroAndBranchInstruction::new(
                                    macro_,
                                    Ptr::to(&mut rt::scoped(vector::new_copy_3(constexpr_arguments.p())).0),
                                    return_continuation,
                                    Ptr::to(&mut rt::scoped(vector::new_copy_2(label_blocks.p())).0),
                                    catch_block
                                ))
                                .0
                            )))
                            .0
                        ))
                    );
                    rt::ok!(self.generate_catch_block(catch_block));
                    for i in 0..label_count {
                        let label = *arguments.labels.index_mut(i);
                        let callee_label_parameters: usize = callable.signature().labels.index(i).types.size();
                        if label.parameter_types.size() != callee_label_parameters {
                            rt::local!(s, stringstream);
                            s.construct();
                            let _s = rt::guard(s);
                            {
                                rt::temp!(t, string);
                                rt::temp!(t_2, string);
                                print_str(
                                    print_string(
                                        print_str(
                                            print_string(
                                                print_str(
                                                    print_string(
                                                        print_str(
                                                            s.cast::<u8>()
                                                                .add(offset_of!(stringstream, vptr_16))
                                                                .cast(),
                                                            c"label ".p(),
                                                        ),
                                                        label.name(),
                                                    ),
                                                    c" doesn't have the right number of parameters (found ".p(),
                                                ),
                                                {
                                                    to_string_usize(t.p().raw(), label.parameter_types.size());
                                                    t.live()
                                                },
                                            ),
                                            c" expected ".p(),
                                        ),
                                        {
                                            to_string_usize(t_2.p().raw(), callee_label_parameters);
                                            t_2.live()
                                        },
                                    ),
                                    c")".p(),
                                );
                            }
                            {
                                rt::temp!(t, string);
                                {
                                    report_error_with_arg::<string, string>({
                                        s.str(t.p());
                                        t.live()
                                    });
                                    return rt::nothing();
                                }
                            }
                        }
                        self.assembler().bind(*label_blocks.index_mut(i));
                        {
                            rt::temp!(t, TypeVector);
                            rt::ok!(
                                self.assembler().goto_with_preserved_slots(
                                    label.block,
                                    ({
                                        rt::ok!(lower_parameter_types(
                                            t.p(),
                                            callable.signature().labels.index(i).types.p()
                                        ));
                                        t.live()
                                    })
                                    .size()
                                )
                            );
                        }
                        let mut j: usize = 0;
                        let range = callable.signature().labels.index(i).types.p();
                        for t in rt::values(range.begin().__i, range.end().__i) {
                            let parameter_type = *label.parameter_types.index_mut(j);
                            if !t.dyn_is_subtype_of(parameter_type) {
                                {
                                    report_error_type_type(
                                        Ptr::new(rt::literal(b"mismatch of label parameters (label expects \0")),
                                        parameter_type,
                                        Ptr::new(rt::literal(b" but macro produces \0")),
                                        t,
                                        Ptr::new(rt::literal(b" for parameter \0")),
                                        Ptr::to(&mut (i + 1)),
                                        Ptr::new(rt::literal(b")\0")),
                                    );
                                    return rt::nothing();
                                };
                            }
                            j = j.wrapping_add(1);
                        }
                    }
                    if return_continuation.to_bool() {
                        self.assembler().bind(*return_continuation.deref_mut());
                        let return_slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                        ret.construct_with_stack_range(return_type, self.assembler().top_range(return_slot_count));
                        return;
                    } else {
                        rt::ok!(VisitResult::never_result(ret));
                        return;
                    }
                }
            } else {
                let runtime_function: Ptr<RuntimeFunction> = RuntimeFunction::dynamic_cast(callable.cast());
                if !runtime_function.is_null() {
                    let catch_block: optional_2<Ptr<Block>> = rt::ok!(self.get_catch_block());
                    rt::ok!(
                        self.assembler().emit(Ptr::to(
                            &mut rt::scoped(Instruction::new(Ptr::to(
                                &mut rt::scoped(CallRuntimeInstruction::new(
                                    is_tailcall,
                                    runtime_function,
                                    argument_range.size(),
                                    catch_block
                                ))
                                .0
                            )))
                            .0
                        ))
                    );
                    rt::ok!(self.generate_catch_block(catch_block));
                    if is_tailcall || return_type == rt::ok!(TypeOracle::get_never_type()) {
                        rt::ok!(VisitResult::never_result(ret));
                    } else {
                        let mut slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                        rt::dcheck!(slot_count <= 1);
                        // TODO(turbofan): Actually, runtime functions have to return a value, so
                        // we should assert slot_count == 1 here.
                        ret.construct_with_stack_range(return_type, self.assembler().top_range(slot_count));
                    }
                } else {
                    let intrinsic: Ptr<Intrinsic> = Intrinsic::dynamic_cast(callable.cast());
                    if !intrinsic.is_null() {
                        if eq_str(intrinsic.external_name(), c"%SizeOf".p()) {
                            if specialization_types.size() != 1 {
                                {
                                    report_error_with_arg::<Ptr<[i8; 42]>, [i8; 42]>(Ptr::new(rt::literal(
                                        b"%SizeOf must take a single type parameter\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            let type_ = *specialization_types.index(0);
                            rt::scoped!(string, size_string = string::new());
                            {
                                rt::local!(size, OptionalUsizeTuple);
                                rt::ok!(size_of_(size, type_));
                                let _size = rt::guard(size);
                                if size.to_bool() {
                                    size_string.assign_str_str_2(get_mut_1((*size).deref_mut()));
                                } else {
                                    {
                                        rt::temp!(t, MessageBuilder);
                                        rt::ok!(error_i8_i8::<9, _, 15>(
                                            t.p(),
                                            Ptr::new(rt::literal(b"size of \0")),
                                            type_,
                                            Ptr::new(rt::literal(b" is not known.\0"))
                                        ));
                                        t.live();
                                    }
                                }
                            }
                            rt::ok!(cpp_constant(ret, return_type, size_string.p()));
                        } else if eq_str(intrinsic.external_name(), c"%ClassHasMapConstant".p()) {
                            let type_ = *specialization_types.index(0);
                            let class_type: Ptr<ClassType> = ClassType::dynamic_cast(type_.cast());
                            if class_type.is_null() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 54]>, [i8; 54]>(Ptr::new(rt::literal(
                                        b"%ClassHasMapConstant must take a class type parameter\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            // If the class isn't actually used as the parameter to a TNode,
                            // then we can't rely on the class existing in C++ or being of the same
                            // type (e.g. it could be a template), so don't use the template CSA
                            // machinery for accessing the class' map.
                            if {
                                rt::temp!(t, string);
                                !eq(class_type.name(), {
                                    rt::ok!(class_type.get_generated_t_node_type_name(t.p()));
                                    t.live()
                                })
                            } {
                                ret.construct(
                                    return_type,
                                    Ptr::to(
                                        &mut rt::scoped(string::with_value(c"false".p(), rt::zeroed!(allocator<i8>))).0,
                                    ),
                                );
                                return;
                            } else if GlobalContext::output_rust() {
                                {
                                    rt::temp!(t, string);
                                    rt::temp!(t_2, string);
                                    rt::temp!(t_3, string);
                                    ret.construct(return_type, {
                                        add_string(
                                            t_3.p(),
                                            {
                                                RustBorder::typed_function(
                                                    t_2.p(),
                                                    {
                                                        *t.p().m() = string::with_value(
                                                            c"ClassHasMapConstant".p(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    },
                                                    class_type.name(),
                                                );
                                                t_2.live()
                                            },
                                            c"(state_)".p(),
                                        );
                                        t_3.live()
                                    });
                                }
                                return;
                            } else {
                                {
                                    rt::temp!(t, string);
                                    rt::temp!(t_2, string);
                                    rt::temp!(t_3, string);
                                    ret.construct(return_type, {
                                        add_string(
                                            t_3.p(),
                                            {
                                                add_string_string_copy(
                                                    t_2.p(),
                                                    {
                                                        *t.p().m() = string::with_value(
                                                            c"CodeStubAssembler(state_).ClassHasMapConstant<".p(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    },
                                                    class_type.name(),
                                                );
                                                t_2.live()
                                            },
                                            c">()".p(),
                                        );
                                        t_3.live()
                                    });
                                }
                                return;
                            }
                        } else if eq_str(intrinsic.external_name(), c"%MinInstanceType".p()) {
                            if specialization_types.size() != 1 {
                                {
                                    report_error_with_arg::<Ptr<[i8; 51]>, [i8; 51]>(Ptr::new(rt::literal(
                                        b"%MinInstanceType must take a single type parameter\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            let type_ = *specialization_types.index(0);
                            let class_type: Ptr<ClassType> = ClassType::dynamic_cast(type_.cast());
                            if class_type.is_null() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 50]>, [i8; 50]>(Ptr::new(rt::literal(
                                        b"%MinInstanceType must take a class type parameter\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            rt::local!(instance_types, pair<string, string>);
                            rt::ok!(get_class_instance_type_range(instance_types, class_type));
                            let _instance_types = rt::guard(instance_types);
                            rt::ok!(cpp_constant(ret, return_type, instance_types.first.p()));
                            return;
                        } else if eq_str(intrinsic.external_name(), c"%MaxInstanceType".p()) {
                            if specialization_types.size() != 1 {
                                {
                                    report_error_with_arg::<Ptr<[i8; 51]>, [i8; 51]>(Ptr::new(rt::literal(
                                        b"%MaxInstanceType must take a single type parameter\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            let type_ = *specialization_types.index(0);
                            let class_type: Ptr<ClassType> = ClassType::dynamic_cast(type_.cast());
                            if class_type.is_null() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 50]>, [i8; 50]>(Ptr::new(rt::literal(
                                        b"%MaxInstanceType must take a class type parameter\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            rt::local!(instance_types, pair<string, string>);
                            rt::ok!(get_class_instance_type_range(instance_types, class_type));
                            let _instance_types = rt::guard(instance_types);
                            rt::ok!(cpp_constant(ret, return_type, instance_types.second.p()));
                            return;
                        } else if eq_str(intrinsic.external_name(), c"%RawConstexprCast".p()) {
                            if intrinsic.signature().parameter_types.types.size() != 1
                                || constexpr_arguments.size() != 1
                            {
                                {
                                    report_error_with_arg::<Ptr<[i8; 67]>, [i8; 67]>(Ptr::new(rt::literal(
                                        b"%RawConstexprCast must take a single parameter with constexpr type\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            if !return_type.dyn_is_constexpr() {
                                rt::local!(s, stringstream);
                                s.construct();
                                let _s = rt::guard(s);
                                print_str(
                                    rt::ok!(print_type(
                                        s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        return_type
                                    )),
                                    c" return type for %RawConstexprCast is not constexpr".p(),
                                );
                                {
                                    rt::temp!(t, string);
                                    {
                                        report_error_with_arg::<string, string>({
                                            s.str(t.p());
                                            t.live()
                                        });
                                        return rt::nothing();
                                    }
                                }
                            }
                            if GlobalContext::output_rust() {
                                {
                                    rt::temp!(t, string);
                                    ret.construct(return_type, {
                                        rt::ok!(RustBorder::static_cast(
                                            t.p(),
                                            return_type,
                                            *intrinsic.signature().parameter_types.types.index(0),
                                            constexpr_arguments.index_mut(0)
                                        ));
                                        t.live()
                                    });
                                }
                                return;
                            }
                            rt::local!(result, stringstream);
                            result.construct();
                            let _result = rt::guard(result);
                            {
                                rt::temp!(t, string);
                                print_str(
                                    print_string(
                                        print_str(
                                            result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"static_cast<".p(),
                                        ),
                                        {
                                            rt::ok!(return_type.get_generated_type_name(t.p()));
                                            t.live()
                                        },
                                    ),
                                    c">(".p(),
                                );
                            }
                            print_string(
                                result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                constexpr_arguments.index_mut(0),
                            );
                            print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c")".p());
                            {
                                rt::temp!(t, string);
                                ret.construct(return_type, {
                                    result.str(t.p());
                                    t.live()
                                });
                            }
                            return;
                        } else if eq_str(intrinsic.external_name(), c"%IndexedFieldLength".p()) {
                            let type_ = *specialization_types.index(0);
                            let class_type: Ptr<ClassType> = ClassType::dynamic_cast(type_.cast());
                            if class_type.is_null() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 53]>, [i8; 53]>(Ptr::new(rt::literal(
                                        b"%IndexedFieldLength must take a class type parameter\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            let field: Ptr<Field> = {
                                rt::temp!(t, string);
                                rt::ok!(class_type.lookup_field({
                                    unquote_constexpr_string(t.p(), constexpr_arguments.index_mut(0));
                                    t.live()
                                }))
                            };
                            {
                                rt::temp!(t, VisitResult);
                                rt::ok!(self.generate_array_length(
                                    ret,
                                    {
                                        t.p().construct_with_stack_range(type_, argument_range);
                                        t.live()
                                    },
                                    field
                                ));
                            }
                            return;
                        } else if eq_str(intrinsic.external_name(), c"%MakeLazy".p()) {
                            if (*specialization_types.index(0)).is_struct_type() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 47]>, [i8; 47]>(Ptr::new(rt::literal(
                                        b"%MakeLazy can't use macros that return structs\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            rt::local!(getter_name, string);
                            unquote_constexpr_string(getter_name, constexpr_arguments.index_mut(0));
                            let _getter_name = rt::guard(getter_name);
                            // Normally the parser would split namespace names for us, but we
                            // sidestepped it by putting the macro name in a string literal.
                            rt::local!(qualified_getter_name, QualifiedName);
                            QualifiedName::parse(qualified_getter_name, getter_name.to_basic_string_view());
                            let _qualified_getter_name = rt::guard(qualified_getter_name);
                            // converted_arguments contains all of the arguments to %MakeLazy. We're
                            // looking for a function that takes all but the first.
                            rt::scoped!(Arguments, arguments_to_getter = Arguments::new());
                            arguments_to_getter.parameters.insert_copy_with_last_wrap_iter_ptr_3(
                                __wrap_iter::<Ptr<VisitResult>>::from_ptr(arguments_to_getter.parameters.begin_mut()),
                                converted_arguments.begin_mut().add(1),
                                converted_arguments.end_mut(),
                            );
                            let callable_macro: Ptr<Callable> = {
                                rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
                                rt::temp!(t_2, TypeVector);
                                rt::ok!(self.lookup_callable(
                                    qualified_getter_name,
                                    {
                                        rt::ok!(Declarations::lookup(t.p(), qualified_getter_name));
                                        t.live()
                                    },
                                    arguments_to_getter.p(),
                                    {
                                        *t_2.p().m() = TypeVector::new();
                                        t_2.live()
                                    }
                                ))
                            };
                            let getter: Ptr<Macro> = Macro::dynamic_cast(callable_macro.cast());
                            if getter.is_null() || getter.is_method() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 65]>, [i8; 65]>(Ptr::new(rt::literal(
                                        b"%MakeLazy expects a macro, not builtin or other type of callable\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            if !getter.signature().labels.empty() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 42]>, [i8; 42]>(Ptr::new(rt::literal(
                                        b"%MakeLazy requires a macro with no labels\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            if !getter.signature().return_type.dyn_is_subtype_of(*specialization_types.index(0)) {
                                {
                                    report_error_type::<32, _, 12>(
                                        Ptr::new(rt::literal(b"%MakeLazy expected return type \0")),
                                        *specialization_types.index(0),
                                        Ptr::new(rt::literal(b" but found \0")),
                                        getter.signature().return_type,
                                    );
                                    return rt::nothing();
                                };
                            }
                            if getter.signature().implicit_count > 0 {
                                {
                                    report_error_with_arg::<Ptr<[i8; 55]>, [i8; 55]>(Ptr::new(rt::literal(
                                        b"Implicit parameters are not yet supported in %MakeLazy\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            getter.set_used(); // Prevent warnings about unused macros.
                            // Now that we've looked up the getter macro, we have to convert the
                            // arguments again, so that, for example, constexpr arguments can be
                            // coerced to non-constexpr types and put on the stack.

                            rt::scoped!(vector<VisitResult, allocator<VisitResult>>, converted_arguments_for_getter = vector::<VisitResult, allocator<VisitResult>>::new());
                            let mut argument_range_for_getter: StackRange = self.assembler().top_range(0);
                            rt::scoped!(vector<string, allocator<string>>, constexpr_arguments_for_getter = vector::<string, allocator<string>>::new());
                            let mut arg_count: usize = 0;
                            for arg in rt::each(
                                arguments_to_getter.parameters.begin_mut().__i,
                                arguments_to_getter.parameters.end_mut().__i,
                            ) {
                                // DCHECK_LT(arg_count, getter->signature().types().size());
                                let to_type = *getter.signature().types().index(arg_count);
                                arg_count = arg_count.wrapping_add(1);
                                {
                                    rt::temp!(t, VisitResult);
                                    rt::ok!(self.add_call_parameter(
                                        getter.cast(),
                                        {
                                            t.p().construct_copy(arg);
                                            t.live()
                                        },
                                        to_type,
                                        converted_arguments_for_getter.p(),
                                        argument_range_for_getter.p(),
                                        constexpr_arguments_for_getter.p(),
                                        /* inline_macro= */ false
                                    ));
                                }
                            }
                            // Now that the arguments are prepared, emit the instruction that consumes
                            // them.
                            rt::ok!(
                                self.assembler().emit(Ptr::to(
                                    &mut rt::scoped(Instruction::new(Ptr::to(
                                        &mut rt::scoped(MakeLazyNodeInstruction::new(
                                            getter,
                                            return_type,
                                            Ptr::to(
                                                &mut rt::scoped(vector::new_move(constexpr_arguments_for_getter.p())).0
                                            )
                                        ))
                                        .0
                                    )))
                                    .0
                                ))
                            );
                            ret.construct_with_stack_range(return_type, self.assembler().top_range(1));
                            return;
                        } else if eq_str(intrinsic.external_name(), c"%FieldSlice".p()) {
                            let type_ = *specialization_types.index(0);
                            let class_type: Ptr<ClassType> = ClassType::dynamic_cast(type_.cast());
                            if class_type.is_null() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 56]>, [i8; 56]>(Ptr::new(rt::literal(
                                        b"The first type parameter to %FieldSlice must be a class\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            let field: Ptr<Field> = {
                                rt::temp!(t, string);
                                rt::ok!(class_type.lookup_field({
                                    unquote_constexpr_string(t.p(), constexpr_arguments.index_mut(0));
                                    t.live()
                                }))
                            };
                            let expected_slice_type: Ptr<Type> = if field.const_qualified {
                                rt::ok!(TypeOracle::get_const_slice_type(field.name_and_type.type_))
                            } else {
                                rt::ok!(TypeOracle::get_mutable_slice_type(field.name_and_type.type_))
                            };
                            let declared_slice_type = *specialization_types.index(1);
                            if expected_slice_type != declared_slice_type {
                                {
                                    rt::temp!(t, MessageBuilder);
                                    error_with_arg::<Ptr<[i8; 92]>, [i8; 92]>(t.p(), Ptr::new(rt::literal(b"The second type parameter to %FieldSlice must be the precise slice type for the named field\0")));
                                    t.live();
                                }
                            }
                            rt::local!(ref_, LocationReference);
                            {
                                rt::temp!(t, VisitResult);
                                rt::ok!(self.generate_field_reference(
                                    ref_,
                                    {
                                        t.p().construct_with_stack_range(type_, argument_range);
                                        t.live()
                                    },
                                    field,
                                    class_type,
                                    /* treat_optional_as_indexed= */ true
                                ));
                            }
                            let _ref = rt::guard(ref_);
                            if !ref_.is_heap_slice() {
                                {
                                    report_error_with_arg::<Ptr<[i8; 50]>, [i8; 50]>(Ptr::new(rt::literal(
                                        b"%FieldSlice expected an indexed or optional field\0",
                                    )));
                                    return rt::nothing();
                                };
                            }
                            ret.construct_copy(ref_.heap_slice());
                            return;
                        } else {
                            rt::ok!(
                                self.assembler().emit(Ptr::to(
                                    &mut rt::scoped(Instruction::new(Ptr::to(
                                        &mut rt::scoped(CallIntrinsicInstruction::new(
                                            intrinsic,
                                            Ptr::to(&mut rt::scoped(TypeVector::new_copy_2(specialization_types)).0),
                                            Ptr::to(&mut rt::scoped(vector::new_copy_3(constexpr_arguments.p())).0)
                                        ))
                                        .0
                                    )))
                                    .0
                                ))
                            );
                            let return_slot_count: usize =
                                rt::ok!(lowered_slot_count(intrinsic.signature().return_type));
                            ret.construct_with_stack_range(return_type, self.assembler().top_range(return_slot_count));
                            return;
                        }
                    } else {
                        unreachable!();
                    }
                }
            }
        }
    }

    pub unsafe fn generate_call_qualified_name(
        &self,
        ret: Ptr<VisitResult>,
        callable_name: Ptr<QualifiedName>,
        arguments: Ptr<Arguments>,
        specialization_types: Ptr<TypeVector>,
        is_tailcall: bool,
    ) {
        let callable: Ptr<Callable> = {
            rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
            rt::ok!(self.lookup_callable(
                callable_name,
                {
                    rt::ok!(Declarations::lookup(t.p(), callable_name));
                    t.live()
                },
                arguments,
                specialization_types
            ))
        };
        {
            rt::temp!(t, OptionalLocationReference);
            rt::temp!(t_2, Arguments);
            rt::ok!(self.generate_call_callable(
                ret,
                callable,
                {
                    t.p().construct_from_nullopt_t(NULLOPT);
                    t.live()
                },
                {
                    *t_2.p().m() = Arguments::new_copy(arguments);
                    t_2.live()
                },
                specialization_types,
                is_tailcall
            ));
        }
    }

    pub unsafe fn visit_call_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<CallExpression>, is_tailcall: bool) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        if eq_str(expr.callee.name.value.p(), c"&".p()) && expr.arguments.size() == 1 {
            let loc_expr: Ptr<LocationExpression> =
                LocationExpression::dynamic_cast((*expr.arguments.index_mut(0)).cast());
            if !loc_expr.is_null() {
                rt::local!(ref_, LocationReference);
                rt::ok!(self.get_location_reference(ref_, loc_expr.cast()));
                let _ref = rt::guard(ref_);
                if ref_.is_heap_reference() {
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(scope.yield_(ret, {
                            t.p().construct_copy(ref_.heap_reference());
                            t.live()
                        }));
                    }
                    return;
                }
                if ref_.is_heap_slice() {
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(scope.yield_(ret, {
                            t.p().construct_copy(ref_.heap_slice());
                            t.live()
                        }));
                    }
                    return;
                }
            }
            {
                report_error_with_arg::<Ptr<[i8; 35]>, [i8; 35]>(Ptr::new(rt::literal(
                    b"Unable to create a heap reference.\0",
                )));
                return rt::nothing();
            };
        }
        rt::scoped!(Arguments, arguments = Arguments::new());
        rt::scoped!(
            QualifiedName,
            name = QualifiedName::with_namespace_qualification(
                Ptr::to(&mut rt::scoped(vector::new_copy_3(expr.callee.namespace_qualification.p())).0),
                Ptr::to(&mut rt::scoped(string::new_copy(expr.callee.name.value.p())).0)
            )
        );
        let mut specialization_types = rt::room!(TypeVector);
        rt::ok!(TypeVisitor::compute_type_vector(specialization_types.p(), expr.callee.generic_arguments.p()));
        let _specialization_types = rt::guard(specialization_types.p());
        let has_template_arguments: bool = !specialization_types.empty();
        for arg in rt::values(expr.arguments.begin_mut().__i, expr.arguments.end_mut().__i) {
            {
                rt::temp!(t, VisitResult);
                arguments.parameters.push_back_move_5({
                    rt::ok!(self.visit_expression(t.p(), arg));
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, VectorLocalLabel);
            arguments.labels.assign_move_move_2({
                rt::ok!(self.labels_from_identifiers(t.p(), expr.labels.p()));
                t.live()
            });
        }
        if !has_template_arguments
            && name.namespace_qualification.empty()
            && rt::ok!(self.try_lookup_local_value(name.name.p())).to_bool()
        {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(scope.yield_(ret, {
                    rt::ok!(self.generate_pointer_call(t.p(), expr.callee.cast(), arguments.p(), is_tailcall));
                    t.live()
                }));
            }
        } else {
            if GlobalContext::collect_language_server_data() {
                let callable: Ptr<Callable> = {
                    rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
                    rt::ok!(self.lookup_callable(
                        name.p(),
                        {
                            rt::ok!(Declarations::lookup(t.p(), name.p()));
                            t.live()
                        },
                        arguments.p(),
                        specialization_types.p()
                    ))
                };
                LanguageServerData::add_definition(expr.callee.name.pos, callable.identifier_position());
            }
            if GlobalContext::collect_kythe_data() {
                let callable: Ptr<Callable> = {
                    rt::temp!(t, vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>);
                    rt::ok!(self.lookup_callable(
                        name.p(),
                        {
                            rt::ok!(Declarations::lookup(t.p(), name.p()));
                            t.live()
                        },
                        arguments.p(),
                        specialization_types.p()
                    ))
                };
                let caller = *ContextualVariable::<CurrentCallable, Ptr<Callable>>::get();
                KytheData::add_call(caller, expr.callee.name.pos, callable);
            }
            if eq_str(expr.callee.name.value.p(), c"!".p()) && arguments.parameters.size() == 1 {
                self.propagate_bitfield_mark(*expr.arguments.index_mut(0), expr.cast());
            }
            if eq_str(expr.callee.name.value.p(), c"==".p()) && arguments.parameters.size() == 2 {
                if arguments.parameters.index_mut(0).type_().dyn_is_constexpr() {
                    self.propagate_bitfield_mark(*expr.arguments.index_mut(1), expr.cast());
                } else if arguments.parameters.index_mut(1).type_().dyn_is_constexpr() {
                    self.propagate_bitfield_mark(*expr.arguments.index_mut(0), expr.cast());
                }
            }
            {
                rt::temp!(t, Arguments);
                rt::temp!(t_2, VisitResult);
                rt::ok!(scope.yield_(ret, {
                    rt::ok!(self.generate_call_qualified_name(
                        t_2.p(),
                        name.p(),
                        {
                            *t.p().m() = Arguments::new_copy(arguments.p());
                            t.live()
                        },
                        specialization_types.p(),
                        is_tailcall
                    ));
                    t_2.live()
                }));
            }
        }
    }

    pub unsafe fn visit_call_method_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<CallMethodExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        rt::scoped!(Arguments, arguments = Arguments::new());
        rt::scoped!(string, method_name = string::new_copy(expr.method.name.value.p()));
        let mut specialization_types = rt::room!(TypeVector);
        rt::ok!(TypeVisitor::compute_type_vector(specialization_types.p(), expr.method.generic_arguments.p()));
        let _specialization_types = rt::guard(specialization_types.p());
        rt::local!(target, LocationReference);
        rt::ok!(self.get_location_reference(target, expr.target));
        let _target = rt::guard(target);
        if !target.is_variable_access() {
            rt::local!(result, VisitResult);
            rt::ok!(self.generate_fetch_from_location(result, target));
            let _result = rt::guard(result);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, string);
                rt::temp!(t_3, LocationReference);
                target.assign_move({
                    LocationReference::temporary_with_temporary(
                        t_3.p(),
                        {
                            t.p().construct_copy(result);
                            t.live()
                        },
                        {
                            *t_2.p().m() = string::with_value(c"this parameter".p(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
        }
        let target_type: Ptr<AggregateType> =
            Ptr::to(&mut (*(*Ptr::to(&mut rt::ok!(target.referenced_type()))).deref_move()).aggregate_supertype())
                .value_or_move_ptrrtcvoid(Ptr::to(&mut Ptr::null()));
        if target_type.is_null() {
            {
                report_error_with_arg::<Ptr<[i8; 49]>, [i8; 49]>(Ptr::new(rt::literal(
                    b"target of method call not a struct or class type\0",
                )));
                return rt::nothing();
            };
        }
        for arg in rt::values(expr.arguments.begin_mut().__i, expr.arguments.end_mut().__i) {
            {
                rt::temp!(t, VisitResult);
                arguments.parameters.push_back_move_5({
                    rt::ok!(self.visit_expression(t.p(), arg));
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, VectorLocalLabel);
            arguments.labels.assign_move_move_2({
                rt::ok!(self.labels_from_identifiers(t.p(), expr.labels.p()));
                t.live()
            });
        }
        let mut argument_types = rt::room!(TypeVector);
        arguments.parameters.compute_type_vector(argument_types.p());
        let _argument_types = rt::guard(argument_types.p());
        // DCHECK_EQ(expr->method->namespace_qualification.size(), 0);
        let _qualified_name =
            rt::scoped(QualifiedName::new(Ptr::to(&mut rt::scoped(string::new_copy(method_name.p())).0)));
        let callable = rt::ok!(self.lookup_method(
            method_name.p(),
            target_type,
            arguments.p(),
            Ptr::to(&mut rt::scoped(TypeVector::new()).0)
        ))
        .cast::<Callable>();
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(expr.method.name.pos, callable.identifier_position());
        }
        if GlobalContext::collect_kythe_data() {
            let caller = *ContextualVariable::<CurrentCallable, Ptr<Callable>>::get();
            KytheData::add_call(caller, expr.method.name.pos, callable);
        }
        {
            rt::temp!(t, OptionalLocationReference);
            rt::temp!(t_2, Arguments);
            rt::temp!(t_3, TypeVector);
            rt::temp!(t_4, VisitResult);
            rt::ok!(scope.yield_(ret, {
                rt::ok!(self.generate_call_callable(
                    t_4.p(),
                    callable,
                    {
                        t.p().construct_from_value_ref(target);
                        t.live()
                    },
                    {
                        *t_2.p().m() = Arguments::new_copy(arguments.p());
                        t_2.live()
                    },
                    {
                        *t_3.p().m() = TypeVector::new();
                        t_3.live()
                    },
                    false
                ));
                t_4.live()
            }));
        }
    }

    pub unsafe fn visit_intrinsic_call_expression(&self, ret: Ptr<VisitResult>, expr: Ptr<IntrinsicCallExpression>) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        rt::scoped!(Arguments, arguments = Arguments::new());
        let mut specialization_types = rt::room!(TypeVector);
        rt::ok!(TypeVisitor::compute_type_vector(specialization_types.p(), expr.generic_arguments.p()));
        let _specialization_types = rt::guard(specialization_types.p());
        for arg in rt::values(expr.arguments.begin_mut().__i, expr.arguments.end_mut().__i) {
            {
                rt::temp!(t, VisitResult);
                arguments.parameters.push_back_move_5({
                    rt::ok!(self.visit_expression(t.p(), arg));
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_3, Arguments);
            rt::temp!(t_2, VisitResult);
            rt::ok!(scope.yield_(ret, {
                rt::ok!(self.generate_call(
                    t_2.p(),
                    {
                        *t.p().m() = string::new_copy(expr.name.value.p());
                        t.live()
                    },
                    {
                        *t_3.p().m() = Arguments::new_copy(arguments.p());
                        t_3.live()
                    },
                    specialization_types.p(),
                    false
                ));
                t_2.live()
            }));
        }
    }

    pub unsafe fn generate_branch(&self, condition: Ptr<VisitResult>, true_block: Ptr<Block>, false_block: Ptr<Block>) {
        rt::dcheck!({
            rt::temp!(t_1, VisitResult);
            (*condition).eq({
                t_1.p().construct_with_stack_range(TypeOracle::get_bool_type(), self.assembler().top_range(1));
                t_1.live()
            })
        });
        rt::ok!(self.assembler().branch(true_block, false_block));
    }

    pub unsafe fn generate_bool_constant(&self, ret: Ptr<VisitResult>, constant: bool) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, VisitResult);
            rt::ok!(self.generate_implicit_convert(ret, rt::ok!(TypeOracle::get_bool_type()), {
                t_2.p().construct(rt::ok!(TypeOracle::get_constexpr_bool_type()), {
                    *t.p().m() = string::with_value(
                        if constant { c"true".p() } else { c"false".p() },
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
                t_2.live()
            }));
        }
    }

    pub unsafe fn generate_expression_branch(
        &self,
        expression: Ptr<Expression>,
        true_block: Ptr<Block>,
        false_block: Ptr<Block>,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(self.p()));
        rt::local!(expression_result, VisitResult);
        rt::ok!(self.visit_expression(expression_result, expression));
        let _expression_result = rt::guard(expression_result);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            rt::temp!(t_3, VisitResult);
            expression_result.assign_move({
                rt::ok!(stack_scope.yield_(t_3.p(), {
                    rt::ok!(self.generate_implicit_convert(t_2.p(), rt::ok!(TypeOracle::get_bool_type()), {
                        t.p().construct_copy(expression_result);
                        t.live()
                    }));
                    t_2.live()
                }));
                t_3.live()
            });
        }
        rt::ok!(self.generate_branch(expression_result, true_block, false_block));
    }

    pub unsafe fn generate_implicit_convert(
        &self,
        ret: Ptr<VisitResult>,
        destination_type: Ptr<Type>,
        source: Ptr<VisitResult>,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(self.p()));
        if source.type_() == rt::ok!(TypeOracle::get_never_type()) {
            {
                report_error_with_arg::<Ptr<[i8; 47]>, [i8; 47]>(Ptr::new(rt::literal(
                    b"it is not allowed to use a value of type never\0",
                )));
                return rt::nothing();
            };
        }
        if destination_type == source.type_() {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(scope.yield_(ret, {
                    rt::ok!(self.generate_copy(t.p(), source));
                    t.live()
                }));
            }
            return;
        }
        let from: optional_2<Ptr<Type>> =
            rt::ok!(TypeOracle::implicitly_convertable_from(destination_type, source.type_()));
        if from.to_bool() {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, [VisitResult; 1]);
                rt::temp!(t_4, Arguments);
                let mut t_5 = rt::room!([Ptr<Type>; 2]);
                rt::temp!(t_6, TypeVector);
                rt::temp!(t_2, VisitResult);
                rt::ok!(scope.yield_(ret, {
                    rt::ok!(self.generate_call(
                        t_2.p(),
                        {
                            *t.p().m() = string::with_value(*FROM_CONSTEXPR_MACRO_NAME.p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_4.p().m() = Arguments {
                                parameters: VisitResultVector::from_visit_result(initializer_list::<VisitResult>::of(
                                    ({
                                        let a = t_3.p().cast::<VisitResult>();
                                        a.construct_copy(source);
                                        t_3.live()
                                    })
                                    .raw(),
                                )),
                                labels: VectorLocalLabel::new(),
                            };
                            t_4.live()
                        },
                        {
                            *t_6.p().m() = TypeVector::from_initializer_list_ptr(initializer_list::<Ptr<Type>>::of({
                                t_5 = [destination_type, *from.deref_mut()];
                                t_5.p().raw()
                            }));
                            t_6.live()
                        },
                        false
                    ));
                    t_2.live()
                }));
            }
        } else if rt::ok!(is_assignable_from(destination_type, source.type_())) {
            if !source.is_on_stack() {
                if GlobalContext::output_rust() {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, VisitResult);
                        rt::ok!(scope.yield_(ret, {
                            t_2.p().construct(destination_type, {
                                rt::ok!(RustBorder::convert(
                                    t.p(),
                                    destination_type,
                                    source.type_(),
                                    source.constexpr_value()
                                ));
                                t.live()
                            });
                            t_2.live()
                        }));
                    }
                    return;
                }
                // static_cast constexpr values to the right type, for cases where the
                // C++ conversion is not as implicit as the torque one (in particular,
                // `enum class` to its underlying type).
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_6, VisitResult);
                    rt::ok!(scope.yield_(ret, {
                        t_6.p().construct(destination_type, {
                            add_string(
                                t_5.p(),
                                {
                                    add_string_string_copy(
                                        t_4.p(),
                                        {
                                            add_string(
                                                t_3.p(),
                                                {
                                                    add_str(t_2.p(), c"CastIfEnumClass<".p(), {
                                                        rt::ok!(
                                                            destination_type
                                                                .dyn_get_constexpr_generated_type_name(t.p())
                                                        );
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c">(".p(),
                                            );
                                            t_3.live()
                                        },
                                        source.constexpr_value(),
                                    );
                                    t_4.live()
                                },
                                c")".p(),
                            );
                            t_5.live()
                        });
                        t_6.live()
                    }));
                }
                return;
            } else {
                source.set_type(destination_type);
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(scope.yield_(ret, {
                        rt::ok!(self.generate_copy(t.p(), source));
                        t.live()
                    }));
                }
                return;
            }
        } else {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            let top_type: Ptr<TopType> = TopType::dynamic_cast(source.type_().cast());
            if !top_type.is_null() {
                {
                    rt::temp!(t, string);
                    print_string(
                        print_str(
                            rt::ok!(print_type(
                                print_str(
                                    s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"undefined expression of type ".p()
                                ),
                                destination_type
                            )),
                            c": the ".p(),
                        ),
                        {
                            top_type.reason(t.p());
                            t.live()
                        },
                    );
                }
            } else {
                rt::ok!(print_type(
                    print_str(
                        rt::ok!(print_type(
                            print_str(
                                s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"cannot use expression of type ".p()
                            ),
                            source.type_()
                        )),
                        c" as a value of type ".p()
                    ),
                    destination_type
                ));
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    pub unsafe fn generate_label_goto(&self, label: Ptr<LocalLabel>, arguments: optional_3<StackRange>) -> StackRange {
        rt::ok!(self.assembler().goto_with_preserved_slots(
            label.block,
            if arguments.to_bool_2() { arguments.arrow_mut_2().size() } else { 0 }
        ))
    }

    pub unsafe fn labels_from_identifiers(&self, ret: Ptr<VectorLocalLabel>, names: Ptr<NameVector>) {
        *ret.m() = VectorLocalLabel::new();
        let _result = rt::guard(ret);
        ret.reserve_3(names.size());
        for name in rt::each(names.begin().__i, names.end().__i) {
            let label: Ptr<Binding<LocalLabel>> = rt::ok!(self.lookup_label((*name).value.p()));
            ret.push_back_copy_4(label);
            // Link up labels in "otherwise" part of the call expression with
            // either the label in the signature of the calling macro or the label
            // block ofa surrounding "try".
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::add_definition((*name).pos, label.declaration_position());
            }
            // TODO(v8:12261): Might have to track KytheData here.
        }
        core::mem::forget(_result);
    }

    pub unsafe fn lower_parameter(
        &self,
        type_: Ptr<Type>,
        parameter_name: Ptr<string>,
        lowered_parameters: Ptr<Stack<string>>,
    ) -> StackRange {
        let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
        if struct_type.to_bool() {
            let range: StackRange = lowered_parameters.top_range(0);
            let range_2: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
            for field in rt::each(range_2.begin().__i, range_2.end().__i) {
                let parameter_range: StackRange = {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::ok!(self.lower_parameter(
                        field.name_and_type.type_,
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string_copy(t.p(), parameter_name, c".".p());
                                    t.live()
                                },
                                field.name_and_type.name.p(),
                            );
                            t_2.live()
                        },
                        lowered_parameters
                    ))
                };
                range.extend(parameter_range);
            }
            range
        } else {
            lowered_parameters.push(Ptr::to(&mut rt::scoped(string::new_copy(parameter_name)).0));
            lowered_parameters.top_range(1)
        }
    }

    pub unsafe fn lower_label_parameter(
        &self,
        type_: Ptr<Type>,
        parameter_name: Ptr<string>,
        lowered_parameters: Ptr<vector<string, allocator<string>>>,
    ) {
        let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
        if struct_type.to_bool() {
            let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
            for field in rt::each(range.begin().__i, range.end().__i) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_4, string);
                    rt::ok!(self.lower_label_parameter(
                        field.name_and_type.type_,
                        {
                            add_string(
                                t_4.p(),
                                {
                                    add_string_string_copy(
                                        t_2.p(),
                                        {
                                            add_string(
                                                t_3.p(),
                                                {
                                                    add_str_copy(t.p(), c"&((*".p(), parameter_name);
                                                    t.live()
                                                },
                                                c").".p(),
                                            );
                                            t_3.live()
                                        },
                                        field.name_and_type.name.p(),
                                    );
                                    t_2.live()
                                },
                                c")".p(),
                            );
                            t_4.live()
                        },
                        lowered_parameters
                    ));
                }
            }
        } else {
            lowered_parameters.push_back_copy_5(parameter_name);
        }
    }

    pub unsafe fn external_label_name(&self, ret: Ptr<string>, label_name: Ptr<string>) {
        add_str_copy(ret, c"label_".p(), label_name);
    }

    pub unsafe fn external_label_parameter_name(&self, ret: Ptr<string>, label_name: Ptr<string>, i: usize) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_string_string(
                ret,
                {
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"label_".p(), label_name);
                            t.live()
                        },
                        c"_parameter_".p(),
                    );
                    t_2.live()
                },
                {
                    to_string_usize(t_3.p().raw(), i);
                    t_3.live()
                },
            );
        }
    }

    pub unsafe fn external_parameter_name(&self, ret: Ptr<string>, name: Ptr<string>) {
        add_string_string_copy(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c"p_".p(), rt::zeroed!(allocator<i8>))).0),
            name,
        );
    }
}

/// Determine if a callable should be considered as an overload.
pub unsafe fn is_compatible_signature(sig: Ptr<Signature>, types: Ptr<TypeVector>, label_count: usize) -> bool {
    let i: __wrap_iter<Ptr<Ptr<Type>>> = sig.parameter_types.types.begin().add(sig.implicit_count as isize);
    if sig.parameter_types.types.size().wrapping_sub(sig.implicit_count) > types.size() {
        return false;
    }
    if sig.labels.size() != label_count {
        return false;
    }
    for current in rt::values(types.begin().__i, types.end().__i) {
        if eq_wrap_iter(i, sig.parameter_types.types.end()) {
            if !sig.parameter_types.var_args {
                return false;
            }
            if !rt::ok!(is_assignable_from(rt::ok!(TypeOracle::get_object_type()), current)) {
                return false;
            }
        } else if !rt::ok!(is_assignable_from(*i.post_inc(0).deref(), current)) {
            return false;
        }
    }
    true
}

impl ImplementationVisitor {
    pub unsafe fn get_catch_block(&self) -> optional_2<Ptr<Block>> {
        let mut catch_block: optional_2<Ptr<Block>> = optional_2::<Ptr<Block>>::new();
        if rt::ok!(self.try_lookup_label(Ptr::to(
            &mut rt::scoped(string::with_value(*CATCH_LABEL_NAME.p(), rt::zeroed!(allocator<i8>))).0
        )))
        .to_bool()
        {
            catch_block = optional_2::<Ptr<Block>>::from_value(self.assembler().new_block(
                Ptr::to(
                    &mut rt::scoped(optional::<Stack<Ptr<Type>>, OptionalMoveBaseTypePtr>::from_nullopt_t(NULLOPT)).0,
                ),
                true,
            ));
        }
        catch_block
    }

    pub unsafe fn generate_catch_block(&self, catch_block: optional_2<Ptr<Block>>) {
        if catch_block.to_bool() {
            let catch_handler: optional_2<Ptr<Binding<LocalLabel>>> = rt::ok!(self.try_lookup_label(Ptr::to(
                &mut rt::scoped(string::with_value(*CATCH_LABEL_NAME.p(), rt::zeroed!(allocator<i8>))).0
            )));
            // Reset the local scopes to prevent the macro calls below from using the
            // current catch handler.
            rt::local!(bindings_managers_scope, BindingsManagersScope);
            bindings_managers_scope.construct();
            let _bindings_managers_scope = rt::guard(bindings_managers_scope);
            if rt::ok!(self.assembler().current_block_is_complete()) {
                self.assembler().bind(*catch_block.deref_mut());
                {
                    rt::temp!(t, [string; 1]);
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_5, Arguments);
                    rt::temp!(t_6, TypeVector);
                    rt::temp!(t_7, VisitResult);
                    rt::ok!(self.generate_call_qualified_name(
                        t_7.p(),
                        {
                            *t_4.p().m() = QualifiedName::with_namespace_qualification(
                                {
                                    *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            ({
                                                *t.p().m() = [string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                )];
                                                t.live()
                                            })
                                            .raw(),
                                        ),
                                    );
                                    t_2.live()
                                },
                                {
                                    *t_3.p().m() = string::with_value(
                                        c"GetAndResetPendingMessage".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            *t_5.p().m() =
                                Arguments { parameters: VisitResultVector::new(), labels: VectorLocalLabel::new() };
                            t_5.live()
                        },
                        {
                            *t_6.p().m() = TypeVector::new();
                            t_6.live()
                        },
                        false
                    ));
                    t_7.live();
                }
                rt::ok!(self.assembler().goto_with_preserved_slots((*catch_handler.deref_mut()).block, 2));
            } else {
                rt::local!(temp, CfgAssemblerScopedTemporaryBlock);
                temp.construct(self.assembler(), *catch_block.deref_mut());
                let _temp = rt::guard(temp);
                {
                    rt::temp!(t, [string; 1]);
                    rt::temp!(t_2, vector<string, allocator<string>>);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_5, Arguments);
                    rt::temp!(t_6, TypeVector);
                    rt::temp!(t_7, VisitResult);
                    rt::ok!(self.generate_call_qualified_name(
                        t_7.p(),
                        {
                            *t_4.p().m() = QualifiedName::with_namespace_qualification(
                                {
                                    *t_2.p().m() = vector::from_initializer_list_initializer_list_2(
                                        initializer_list::<string>::of(
                                            ({
                                                *t.p().m() = [string::with_value(
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                )];
                                                t.live()
                                            })
                                            .raw(),
                                        ),
                                    );
                                    t_2.live()
                                },
                                {
                                    *t_3.p().m() = string::with_value(
                                        c"GetAndResetPendingMessage".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            *t_5.p().m() =
                                Arguments { parameters: VisitResultVector::new(), labels: VectorLocalLabel::new() };
                            t_5.live()
                        },
                        {
                            *t_6.p().m() = TypeVector::new();
                            t_6.live()
                        },
                        false
                    ));
                    t_7.live();
                }
                rt::ok!(self.assembler().goto_with_preserved_slots((*catch_handler.deref_mut()).block, 2));
            }
        }
    }

    pub unsafe fn visit_all_declarables(&self) {
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, Ptr<Callable>>);
        current_callable.construct_from_ptrrtcvoid(Ptr::to(&mut Ptr::null()));
        let _current_callable = rt::guard(current_callable);
        let all_declarables: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
        // This has to be an index-based loop because all_declarables can be extended
        // during the loop.
        let mut i: usize = 0;
        while i < all_declarables.size() {
            'tried: {
                'caught: {
                    rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
                    rt::ok!(self.visit_declarable(all_declarables.index(i).get(), optional_3::new()), break 'caught);
                    break 'tried;
                }
                if let Some(caught) =
                    rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE")
                {
                    // Recover from compile errors here. The error is recorded already.
                    break 'tried;
                }
                return rt::nothing();
            }
            i += 1;
        }
        if GlobalContext::output_rust() {
            return;
        }
        // Do the same for macros which generate C++ debug code.
        // The set of macros is the same as C++ macros.
        self.m().output_type = OutputType::CCDebug;
        let cc_debug_macros: Ptr<VectorTorqueMacro> = GlobalContext::all_macros_for_cc_debug_output();
        let mut i: usize = 0;
        while i < cc_debug_macros.size() {
            'tried: {
                'caught: {
                    rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
                    rt::ok!(
                        self.visit_declarable(
                            cc_debug_macros.index(i).first.cast(),
                            optional_3::from_value_2(cc_debug_macros.index(i).second)
                        ),
                        break 'caught
                    );
                    break 'tried;
                }
                if let Some(caught_2) =
                    rt::caught::<TorqueAbortCompilation>(c"N2v88internal6torque22TorqueAbortCompilationE")
                {
                    // Recover from compile errors here. The error is recorded already.
                    break 'tried;
                }
                return rt::nothing();
            }
            i += 1;
        }
        self.m().output_type = OutputType::CSA;
    }

    pub unsafe fn visit_declarable(&self, declarable: Ptr<Declarable>, file: optional_3<SourceId>) {
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        current_scope.construct_3(declarable.parent_scope());
        let _current_scope = rt::guard(current_scope);
        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        current_source_position.construct(Ptr::to(&mut declarable.position()));
        let _current_source_position = rt::guard(current_source_position);
        rt::local!(current_file_streams, ContextualVariableScope<CurrentFileStreams, Ptr<PerFileStreams>>);
        current_file_streams.construct_3(GlobalContext::generated_per_file(if file.to_bool() {
            *file.deref_mut_2()
        } else {
            declarable.position().source
        }));
        let _current_file_streams = rt::guard(current_file_streams);
        let callable: Ptr<Callable> = Callable::dynamic_cast(declarable);
        if !callable.is_null() {
            if !callable.should_generate_external_code(self.output_type) {
                *ContextualVariable::<CurrentFileStreams, Ptr<PerFileStreams>>::get().m() = Ptr::null();
            }
        }
        match declarable.kind() {
            DeclarableKind::ExternMacro => {}
            DeclarableKind::TorqueMacro => {
                rt::ok!(self.visit_torque_macro(TorqueMacro::cast(declarable)));
            }
            DeclarableKind::Method => {
                rt::ok!(self.visit_method(Method::cast(declarable)));
            }
            DeclarableKind::Builtin => {
                rt::ok!(self.visit_builtin(Builtin::cast(declarable)));
            }
            DeclarableKind::TypeAlias => {
                rt::ok!(self.visit_type_alias(TypeAlias::cast(declarable)));
            }
            DeclarableKind::NamespaceConstant => {
                rt::ok!(self.visit_namespace_constant(NamespaceConstant::cast(declarable)));
            }
            DeclarableKind::RuntimeFunction
            | DeclarableKind::Intrinsic
            | DeclarableKind::ExternConstant
            | DeclarableKind::Namespace
            | DeclarableKind::GenericCallable
            | DeclarableKind::GenericType => {}
        }
    }
}

pub unsafe fn machine_type_string(ret: Ptr<string>, type_: Ptr<Type>) {
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_smi_type())) {
        *ret.m() = string::with_value(c"MachineType::TaggedSigned()".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_heap_object_type())) {
        *ret.m() = string::with_value(c"MachineType::TaggedPointer()".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
        *ret.m() = string::with_value(c"MachineType::AnyTagged()".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        add_string(
            ret,
            {
                add_str(t_2.p(), c"MachineTypeOf<".p(), {
                    rt::ok!(type_.get_generated_t_node_type_name(t.p()));
                    t.live()
                });
                t_2.live()
            },
            c">::value".p(),
        );
    }
}

pub unsafe fn machine_type_string_plain(p0: *mut string, p1: *const Type) {
    machine_type_string(Ptr::new(p0), Ptr::new(p1))
}

impl ImplementationVisitor {
    pub unsafe fn generate_builtin_definitions_and_interface_descriptors(&self, output_directory: Ptr<string>) {
        rt::local!(builtin_definitions, stringstream);
        builtin_definitions.construct();
        let _builtin_definitions = rt::guard(builtin_definitions);
        rt::scoped!(
            string,
            builtin_definitions_file_name =
                string::with_value(c"builtin-definitions.h".p(), rt::zeroed!(allocator<i8>))
        );
        // This file contains plain interface descriptor definitions and has to be
        // included in the middle of interface-descriptors.h. Thus it is not a normal
        // header file and uses the .inc suffix instead of the .h suffix.
        rt::local!(interface_descriptors, stringstream);
        interface_descriptors.construct();
        let _interface_descriptors = rt::guard(interface_descriptors);
        rt::scoped!(
            string,
            interface_descriptors_file_name =
                string::with_value(c"interface-descriptors.inc".p(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::local!(builtin_definitions_include_guard, utils::IncludeGuardScope);
            builtin_definitions_include_guard.construct(
                builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut rt::scoped(string::new_copy(builtin_definitions_file_name.p())).0),
            );
            let _builtin_definitions_include_guard = rt::guard(builtin_definitions_include_guard);
            print_str(
                builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"\n#define BUILTIN_LIST_FROM_TORQUE(CPP, TFJ_TSA, TFJ, TFC_TSA, TFC, TFS, TFH, ASM) \\\n".p(),
            );
            {
                let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
                for declarable in rt::each(range.begin().__i, range.end().__i) {
                    let builtin: Ptr<Builtin> = Builtin::dynamic_cast(declarable.get());
                    if builtin.is_null() || builtin.is_external() {
                        continue;
                    }
                    if builtin.is_stub() {
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"TFC(".p(),
                                    ),
                                    builtin.external_name(),
                                ),
                                c", ".p(),
                            ),
                            builtin.external_name(),
                        );
                        if !builtin.has_custom_interface_descriptor() {
                            let mut descriptor_name = rt::room!(string);
                            add_string_copy(descriptor_name.p(), builtin.external_name(), c"Descriptor".p());
                            let _descriptor_name = rt::guard(descriptor_name.p());
                            let has_context_parameter: bool = rt::ok!(builtin.signature().has_context_parameter());
                            let first_non_context_parameter = if has_context_parameter { 1i32 } else { 0i32 } as usize;
                            rt::local!(return_types, TypeVector);
                            rt::ok!(lower_type(return_types, builtin.signature().return_type));
                            let _return_types = rt::guard(return_types);
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                interface_descriptors
                                                    .cast::<u8>()
                                                    .add(offset_of!(stringstream, vptr_16))
                                                    .cast(),
                                                c"class ".p(),
                                            ),
                                            descriptor_name.p(),
                                        ),
                                        c" : public StaticCallInterfaceDescriptor<".p(),
                                    ),
                                    descriptor_name.p(),
                                ),
                                c"> {\n".p(),
                            );
                            print_str(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c" public:\n".p(),
                            );
                            // Currently, no torque-defined builtins are directly exposed to
                            // objects inside the sandbox via the code pointer table.
                            print_str(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"  INTERNAL_DESCRIPTOR()\n".p(),
                            );
                            print_str(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"  SANDBOXING_MODE(kSandboxed)\n".p(),
                            );
                            if has_context_parameter {
                                print_str(
                                    interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"  DEFINE_RESULT_AND_PARAMETERS(".p(),
                                );
                            } else {
                                print_str(
                                    interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"  DEFINE_RESULT_AND_PARAMETERS_NO_CONTEXT(".p(),
                                );
                            }
                            interface_descriptors
                                .cast::<u8>()
                                .add(offset_of!(stringstream, vptr_16))
                                .cast::<ostream>()
                                .shl_usize(return_types.size());
                            {
                                let mut i = first_non_context_parameter;
                                while i < builtin.parameter_names().size() {
                                    let parameter = *builtin.parameter_names().index(i);
                                    {
                                        rt::temp!(t, string);
                                        print_string(
                                            print_str(
                                                interface_descriptors
                                                    .cast::<u8>()
                                                    .add(offset_of!(stringstream, vptr_16))
                                                    .cast(),
                                                c", k".p(),
                                            ),
                                            {
                                                camelify_string(t.p(), parameter.value.p());
                                                t.live()
                                            },
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            print_str(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c")\n".p(),
                            );
                            print_str(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"  DEFINE_RESULT_AND_PARAMETER_TYPES(".p(),
                            );
                            rt::ok!(print_comma_separated_list_with_transform_type_vector::<
                                Option<unsafe fn(*mut string, *const Type)>,
                            >(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                return_types,
                                Some(machine_type_string_plain)
                            ));
                            let mut is_first: bool = return_types.empty();
                            {
                                let mut i = first_non_context_parameter;
                                while i < builtin.parameter_names().size() {
                                    let type_ = *builtin.signature().parameter_types.types.index(i);
                                    {
                                        rt::temp!(t, string);
                                        print_string(
                                            print_str(
                                                interface_descriptors
                                                    .cast::<u8>()
                                                    .add(offset_of!(stringstream, vptr_16))
                                                    .cast(),
                                                if is_first { Ptr::new(rt::EMPTY.as_ptr()) } else { c", ".p() },
                                            ),
                                            {
                                                rt::ok!(machine_type_string(t.p(), type_));
                                                t.live()
                                            },
                                        );
                                    }
                                    is_first = false;
                                    i += 1;
                                }
                            }
                            print_str(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c")\n".p(),
                            );
                            print_str(
                                print_string(
                                    print_str(
                                        interface_descriptors
                                            .cast::<u8>()
                                            .add(offset_of!(stringstream, vptr_16))
                                            .cast(),
                                        c"  DECLARE_DEFAULT_DESCRIPTOR(".p(),
                                    ),
                                    descriptor_name.p(),
                                ),
                                c")\n".p(),
                            );
                            print_str(
                                interface_descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"};\n\n".p(),
                            );
                        }
                    } else {
                        print_string(
                            print_str(
                                builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"TFJ(".p(),
                            ),
                            builtin.external_name(),
                        );
                        if builtin.is_var_args_java_script() {
                            print_str(
                                builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c", kDontAdaptArgumentsSentinel".p(),
                            );
                        } else {
                            rt::dcheck!(builtin.is_fixed_args_java_script());
                            // FixedArg javascript builtins need to offer the parameter
                            // count.
                            let parameter_count = builtin.signature().explicit_count() as i32;
                            print_str(
                                print_str(
                                    builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c", JSParameterCount(".p(),
                                )
                                .shl_i32(parameter_count),
                                c")".p(),
                            );
                            // And the receiver is explicitly declared.
                            print_str(
                                builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c", kReceiver".p(),
                            );
                            let mut i = builtin.signature().implicit_count;
                            while i < builtin.parameter_names().size() {
                                let parameter = *builtin.parameter_names().index(i);
                                {
                                    rt::temp!(t, string);
                                    print_string(
                                        print_str(
                                            builtin_definitions
                                                .cast::<u8>()
                                                .add(offset_of!(stringstream, vptr_16))
                                                .cast(),
                                            c", k".p(),
                                        ),
                                        {
                                            camelify_string(t.p(), parameter.value.p());
                                            t.live()
                                        },
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                    print_str(
                        builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c") \\\n".p(),
                    );
                }
            }
            print_str(builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            print_str(
                builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define TORQUE_FUNCTION_POINTER_TYPE_TO_BUILTIN_MAP(V) \\\n".p(),
            );
            {
                let range: Ptr<vector<Ptr<BuiltinPointerType>, allocator<Ptr<BuiltinPointerType>>>> =
                    TypeOracle::all_builtin_pointer_types();
                for type_ in rt::values(range.begin().__i, range.end().__i) {
                    let example_builtin: Ptr<Builtin> = Declarations::find_some_internal_builtin_with_type(type_);
                    if example_builtin.is_null() {
                        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                        current_source_position.construct(Ptr::to(&mut SourcePosition {
                            source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
                            start: LineAndColumn::invalid(),
                            end: LineAndColumn::invalid(),
                        }));
                        let _current_source_position = rt::guard(current_source_position);
                        {
                            report_error_i8_3::<39, _, 2>(
                                Ptr::new(rt::literal(b"unable to find any builtin with type \"\0")),
                                type_,
                                Ptr::new(rt::literal(b"\"\0")),
                            );
                            return rt::nothing();
                        };
                    }
                    print_str(
                        print_string(
                            print_str(
                                print_str(
                                    builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"  V(".p(),
                                )
                                .shl_usize(type_.function_pointer_type_id()),
                                c",".p(),
                            ),
                            example_builtin.external_name(),
                        ),
                        c")\\\n".p(),
                    );
                }
            }
            print_str(builtin_definitions.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.write_file(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), output_directory, c"/".p());
                            t.live()
                        },
                        builtin_definitions_file_name.p(),
                    );
                    t_2.live()
                },
                {
                    builtin_definitions.str(t_3.p());
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.write_file(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), output_directory, c"/".p());
                            t.live()
                        },
                        interface_descriptors_file_name.p(),
                    );
                    t_2.live()
                },
                {
                    interface_descriptors.str(t_3.p());
                    t_3.live()
                },
            );
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldSectionType {
    NoSection = 0,
    WeakSection = 1 << 0,
    StrongSection = 2 << 0,
    ScalarSection = 3 << 0,
}

pub unsafe fn is_pointer_section(type_: FieldSectionType) -> bool {
    matches!(type_, FieldSectionType::WeakSection | FieldSectionType::StrongSection)
}

pub unsafe fn to_string(ret: Ptr<string>, type_: FieldSectionType) {
    match type_ {
        FieldSectionType::NoSection => {
            *ret.m() = string::with_value(c"NoSection".p(), rt::zeroed!(allocator<i8>));
        }
        FieldSectionType::WeakSection => {
            *ret.m() = string::with_value(c"WeakFields".p(), rt::zeroed!(allocator<i8>));
        }
        FieldSectionType::StrongSection => {
            *ret.m() = string::with_value(c"StrongFields".p(), rt::zeroed!(allocator<i8>));
        }
        FieldSectionType::ScalarSection => {
            *ret.m() = string::with_value(c"ScalarFields".p(), rt::zeroed!(allocator<i8>));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldOffsetsGenerator {
    pub vptr: Ptr<rt::Table>,
    pub type_: Ptr<ClassType>,
    pub current_section: FieldSectionType,
    pub completed_sections: FieldSections,
    pub is_finished: bool,
    pub header_size_emitted: bool,
}

impl FieldOffsetsGenerator {
    #[inline]
    pub unsafe fn new(type_: Ptr<ClassType>) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(FIELD_OFFSETS_GENERATOR_VTABLE)),
            type_,
            current_section: FieldSectionType::NoSection,
            completed_sections: FieldSections::from_flag_field_section_type(FieldSectionType::NoSection),
            is_finished: false,
            header_size_emitted: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIELD_OFFSETS_GENERATOR_VTABLE));
        check!(self.is_finished, c"is_finished_");
    }

    #[inline]
    pub unsafe fn record_offset_for(&self, f: Ptr<Field>) {
        check!(!self.is_finished, c"!is_finished_");
        rt::ok!(self.update_section(f));
        // Emit HEADER_SIZE before any indexed field.
        if f.index.base.has_value_2() && !self.header_size_emitted {
            self.p().cast::<ClassFieldOffsetGenerator>().write_marker(Ptr::to(
                &mut rt::scoped(string::with_value(c"kHeaderSize".p(), rt::zeroed!(allocator<i8>))).0,
            ));
            self.m().header_size_emitted = true;
        }
        // For variable-indexed fields we don't know statically how much space the
        // field takes, so report it as zero. For constant-indexed fields with a
        // literal length (e.g. padding[5]) we can compute the size as the literal
        // multiplied by the element size.
        rt::scoped!(string, size_string = string::with_value(c"0".p(), rt::zeroed!(allocator<i8>)));
        if !f.index.base.has_value_2() {
            let mut field_size: usize = 0;
            {
                rt::temp!(t, TupleUsizeString);
                rt::ok!(f.get_field_size_information(t.p()));
                let a = t.live();
                Ptr::to(&mut tie_with_2_args(field_size.p(), size_string.p())).assign_move::<string, _>(a);
            }
        } else if f.index_is_constant {
            let literal: Ptr<IntegerLiteralExpression> =
                IntegerLiteralExpression::dynamic_cast(f.index.arrow().expr.cast());
            if !literal.is_null() {
                let count: optional_2<i32> = literal.value.try_to::<i32>();
                if count.to_bool() {
                    let mut element_size: usize = 0;
                    rt::scoped!(string, element_size_string = string::new());
                    {
                        rt::temp!(t, TupleUsizeString);
                        rt::ok!(f.get_field_size_information(t.p()));
                        let a = t.live();
                        Ptr::to(&mut tie_with_2_args(element_size.p(), element_size_string.p()))
                            .assign_move::<string, _>(a);
                    }
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        rt::temp!(t_5, string);
                        size_string.assign_move({
                            add_string(
                                t_5.p(),
                                {
                                    add_string_string_copy(
                                        t_4.p(),
                                        {
                                            add_string(
                                                t_3.p(),
                                                {
                                                    add_str(t_2.p(), c"(".p(), {
                                                        crate::third_party::libc__::src::src::string::to_string(
                                                            t.p().raw(),
                                                            *count.deref_mut(),
                                                        );
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c" * ".p(),
                                            );
                                            t_3.live()
                                        },
                                        element_size_string.p(),
                                    );
                                    t_4.live()
                                },
                                c")".p(),
                            );
                            t_5.live()
                        });
                    }
                }
            }
        }
        if f.offset.has_value() {
            self.p().cast::<ClassFieldOffsetGenerator>().write_field(f, size_string.p());
        } else {
            rt::ok!(self.p().cast::<ClassFieldOffsetGenerator>().write_field_offset_getter(f));
        }
    }

    #[inline]
    pub unsafe fn finish(&self) {
        self.end(self.current_section);
        if bitand_4(self.completed_sections, FieldSectionType::WeakSection).not() {
            self.begin(FieldSectionType::WeakSection);
            self.end(FieldSectionType::WeakSection);
        }
        if bitand_4(self.completed_sections, FieldSectionType::StrongSection).not() {
            self.begin(FieldSectionType::StrongSection);
            self.end(FieldSectionType::StrongSection);
        }
        self.m().is_finished = true;
        // In the presence of indexed fields, we already emitted HEADER_SIZE before
        // the indexed field.
        if !self.type_.is_shape() && !self.header_size_emitted {
            self.p().cast::<ClassFieldOffsetGenerator>().write_marker(Ptr::to(
                &mut rt::scoped(string::with_value(c"kHeaderSize".p(), rt::zeroed!(allocator<i8>))).0,
            ));
        }
        if !self.type_.is_abstract() && rt::ok!(self.type_.has_static_size()) {
            self.p()
                .cast::<ClassFieldOffsetGenerator>()
                .write_marker(Ptr::to(&mut rt::scoped(string::with_value(c"kSize".p(), rt::zeroed!(allocator<i8>))).0));
        }
    }

    #[inline]
    pub unsafe fn get_section_for(&self, f: Ptr<Field>) -> FieldSectionType {
        let field_type = f.name_and_type.type_;
        if field_type == rt::ok!(TypeOracle::get_void_type()) {
            // Allow void type for marker constants of size zero.
            return self.current_section;
        }
        let mut struct_contents: Flags<ClassificationFlag, i32> =
            <Flags<ClassificationFlag, i32>>::from_flag_classification_flag(ClassificationFlag::Empty);
        let field_as_struct: optional_2<Ptr<StructType>> = field_type.struct_supertype();
        if field_as_struct.to_bool() {
            struct_contents = rt::ok!((*field_as_struct.deref_mut()).classify_contents());
        }
        if bitand_4(struct_contents, ClassificationFlag::StrongTagged).to_mask_type() != 0
            && bitand_4(struct_contents, ClassificationFlag::WeakTagged).to_mask_type() != 0
        {
            // It's okay for a struct to contain both strong and weak data. We'll just
            // treat the whole thing as weak. This is required for DescriptorEntry.
            struct_contents.bitand_assign_flags(
                <Flags<ClassificationFlag, i32>>::from_flag_classification_flag(ClassificationFlag::StrongTagged)
                    .bitnot(),
            );
        }
        let struct_contains_tagged_fields = bitand_4(struct_contents, ClassificationFlag::StrongTagged).to_mask_type()
            != 0
            || bitand_4(struct_contents, ClassificationFlag::WeakTagged).to_mask_type() != 0;
        if struct_contains_tagged_fields && bitand_4(struct_contents, ClassificationFlag::Untagged).to_mask_type() != 0
        {
            // We can't declare what section a struct goes in if it has multiple
            // categories of data within.
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_with_arg::<Ptr<[i8; 90]>, [i8; 90]>(t.p(), Ptr::new(rt::literal(b"Classes do not support fields which are structs containing both tagged and untagged data.\0")));
                    t.live()
                }).position(f.pos);
            }
        }
        if (field_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_strong_tagged_type()))
            || struct_contents.eq(ClassificationFlag::StrongTagged))
            && !f.custom_weak_marking
        {
            FieldSectionType::StrongSection
        } else if field_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) || struct_contains_tagged_fields
        {
            FieldSectionType::WeakSection
        } else {
            FieldSectionType::ScalarSection
        }
    }

    #[inline]
    pub unsafe fn update_section(&self, f: Ptr<Field>) {
        let type_: FieldSectionType = rt::ok!(self.get_section_for(f));
        if self.current_section == type_ {
            return;
        }
        if is_pointer_section(type_) {
            if bitand_4(self.completed_sections, type_).to_mask_type() != 0 {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                                c"cannot declare field ".p(),
                                            ),
                                            f.name_and_type.name.p(),
                                        ),
                                        c" in class ".p(),
                                    ),
                                    self.type_.name(),
                                ),
                                c", because section ".p(),
                            ),
                            {
                                to_string(t.p(), type_);
                                t.live()
                            },
                        ),
                        c" to which it belongs has already been finished.".p(),
                    );
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, MessageBuilder);
                    ({
                        error_with_arg::<string, string>(t_2.p(), {
                            s.str(t.p());
                            t.live()
                        });
                        t_2.live()
                    })
                    .position(f.pos);
                }
            }
        }
        self.end(self.current_section);
        self.m().current_section = type_;
        self.begin(self.current_section);
    }

    #[inline]
    pub unsafe fn begin(&self, type_: FieldSectionType) {
        rt::dcheck!(!matches!(type_, FieldSectionType::NoSection));
        if !is_pointer_section(type_) {
            return;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.p().cast::<ClassFieldOffsetGenerator>().write_marker({
                add_string(
                    t_3.p(),
                    {
                        add_str(t_2.p(), c"kStartOf".p(), {
                            to_string(t.p(), type_);
                            t.live()
                        });
                        t_2.live()
                    },
                    c"Offset".p(),
                );
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn end(&self, type_: FieldSectionType) {
        if !is_pointer_section(type_) {
            return;
        }
        self.completed_sections.bitor_assign(type_);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.p().cast::<ClassFieldOffsetGenerator>().write_marker({
                add_string(
                    t_3.p(),
                    {
                        add_str(t_2.p(), c"kEndOf".p(), {
                            to_string(t.p(), type_);
                            t.live()
                        });
                        t_2.live()
                    },
                    c"Offset".p(),
                );
                t_3.live()
            });
        }
    }
}

pub static FIELD_OFFSETS_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque12_GLOBAL__N_121FieldOffsetsGeneratorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldOffsetsGeneratorVtable {
    pub write_field: unsafe fn(*mut FieldOffsetsGenerator, *const Field, *const string),
    pub write_field_offset_getter: unsafe fn(*mut FieldOffsetsGenerator, *const Field),
    pub write_marker: unsafe fn(*mut FieldOffsetsGenerator, *const string),
    pub destroy: unsafe fn(*mut FieldOffsetsGenerator),
    pub delete: unsafe fn(*mut FieldOffsetsGenerator),
}

impl rt::Destroy for FieldOffsetsGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldOffsetsGenerator) { FieldOffsetsGenerator::destroy(&*this) }
}

pub static FIELD_OFFSETS_GENERATOR_VTABLE: rt::Const<(rt::VTable<FieldOffsetsGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FIELD_OFFSETS_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: FieldOffsetsGeneratorVtable {
            write_field: |p0, p1, p2| rt::pure_virtual(),
            write_field_offset_getter: |p0, p1| rt::pure_virtual(),
            write_marker: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl ImplementationVisitor {
    pub unsafe fn generate_bit_fields(&self, output_directory: Ptr<string>) {
        // Cross-check the hand-written C++ `base::BitField<...>` typedefs named by
        // each `bitfield struct`'s `@cppScope('Class[::Inner]')` annotation against
        // the offsets and widths Torque computes from the .tq decl. All checks live
        // in a single TorqueGeneratedBitFieldAsserts class in bit-field-asserts.cc;
        // classes whose typedefs are private grant it access with a friend
        // declaration. Bitfield structs without @cppScope have no C++ counterpart.
        let file_name = c"bit-field-asserts.cc".p();
        rt::local!(cc_contents, stringstream);
        cc_contents.construct();
        let _cc_contents = rt::guard(cc_contents);
        {
            rt::local!(headers, SetStringString);
            headers.construct();
            let _headers = rt::guard(headers);
            {
                let range: Ptr<VectorBitFieldStructType> = TypeOracle::get_bit_field_struct_types();
                for type_ in rt::each(range.begin().__i, range.end().__i) {
                    if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
                        &type_.arrow().cpp_scope().base,
                    ) {
                        continue;
                    }
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        headers.insert_string({
                            add_string(
                                t_2.p(),
                                {
                                    rt::ok!(SourceFileMap::path_from_v8_root_without_extension(
                                        t.p(),
                                        type_.arrow().get_position().source
                                    ));
                                    t.live()
                                },
                                c".h".p(),
                            );
                            t_2.live()
                        });
                    }
                }
            }
            {
                let begin: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = headers.begin_mut();
                let end: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = headers.end_mut();
                while ne_tree_const_iterator(begin, end) {
                    let header: Ptr<string> = begin.deref();
                    print_str(
                        print_string(
                            print_str(
                                cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"#include \"".p(),
                            ),
                            header,
                        ),
                        c"\"\n".p(),
                    );
                    begin.inc();
                }
            }
            print_str(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            rt::local!(cc_namespaces, NamespaceScope);
            cc_namespaces.construct(
                cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _cc_namespaces = rt::guard(cc_namespaces);
            print_str(
                cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"class TorqueGeneratedBitFieldAsserts {\n".p(),
            );
            {
                let range: Ptr<VectorBitFieldStructType> = TypeOracle::get_bit_field_struct_types();
                for type_ in rt::each(range.begin().__i, range.end().__i) {
                    if !__optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
                        &type_.arrow().cpp_scope().base,
                    ) {
                        continue;
                    }
                    let scope: Ptr<string> = (*type_.arrow().cpp_scope()).deref();
                    print_str(
                        print_source_position(
                            print_str(
                                print_string(
                                    print_str(
                                        cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"  // ".p(),
                                    ),
                                    type_.arrow().name(),
                                ),
                                c" (".p(),
                            ),
                            type_.arrow().get_position(),
                        ),
                        c")\n".p(),
                    );
                    let range_2: Ptr<vector<BitField, allocator<BitField>>> = type_.arrow().fields();
                    for field in rt::each(range_2.begin().__i, range_2.end().__i) {
                        let suffix: Ptr<i8> = if field.num_bits == 1 { c"Bit".p() } else { c"Bits".p() };
                        let mut symbol = rt::room!(string);
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, string);
                            add_string(
                                symbol.p(),
                                {
                                    add_string_string(
                                        t_3.p(),
                                        {
                                            add_string_copy(t.p(), scope, c"::".p());
                                            t.live()
                                        },
                                        {
                                            camelify_string(t_2.p(), field.name_and_type.name.p());
                                            t_2.live()
                                        },
                                    );
                                    t_3.live()
                                },
                                suffix,
                            );
                        }
                        let _symbol = rt::guard(symbol.p());
                        print_str(
                            print_str(
                                print_string(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_string(
                                                    print_str(
                                                        cc_contents
                                                            .cast::<u8>()
                                                            .add(offset_of!(stringstream, vptr_16))
                                                            .cast(),
                                                        c"  static_assert(".p(),
                                                    ),
                                                    symbol.p(),
                                                ),
                                                c"::kShift == ".p(),
                                            )
                                            .shl_i32(field.offset),
                                            c");\n".p(),
                                        ),
                                        c"  static_assert(".p(),
                                    ),
                                    symbol.p(),
                                ),
                                c"::kSize == ".p(),
                            )
                            .shl_i32(field.num_bits),
                            c");\n".p(),
                        );
                    }
                }
            }
            print_str(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"};\n".p());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.write_file(
                {
                    add_string(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), output_directory, c"/".p());
                            t.live()
                        },
                        file_name,
                    );
                    t_2.live()
                },
                {
                    cc_contents.str(t_3.p());
                    t_3.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldOffsetGenerator {
    pub base: FieldOffsetsGenerator,
    pub hdr: Ptr<ostream>,
    pub inl: Ptr<ostream>,
    pub previous_field_end: string,
    pub gen_name: string,
    pub for_cpp_object_layout: bool,
}

rt::derives!(ClassFieldOffsetGenerator, base: FieldOffsetsGenerator);

impl ClassFieldOffsetGenerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CLASS_FIELD_OFFSET_GENERATOR_VTABLE));
        self.gen_name.destroy();
        self.previous_field_end.destroy();
        FieldOffsetsGenerator::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        header: Ptr<ostream>,
        inline_header: Ptr<ostream>,
        type_: Ptr<ClassType>,
        gen_name: Ptr<string>,
        parent: Ptr<ClassType>,
        use_templates: bool,
        for_cpp_object_layout: bool,
    ) -> Self {
        let mut this = Self {
            base: FieldOffsetsGenerator::new(type_),
            hdr: header,
            inl: inline_header,
            previous_field_end: rt::room!(string),
            gen_name: rt::room!(string),
            for_cpp_object_layout: false,
        };
        let _part = rt::part(this.p().cast::<FieldOffsetsGenerator>());
        this.vptr = Ptr::new(rt::table!(CLASS_FIELD_OFFSET_GENERATOR_VTABLE));
        rt::ok!(Self::first_field_start(this.previous_field_end.p(), type_, parent, use_templates));

        this.gen_name = string::new_copy(gen_name);
        this.for_cpp_object_layout = for_cpp_object_layout;
        this
    }

    #[inline]
    pub unsafe fn write_field(&self, f: Ptr<Field>, size_string: Ptr<string>) {
        print_str(print_source_position(print_str(self.hdr, c"  // ".p()), f.pos), c"\n".p());
        let mut field = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string(
                field.p(),
                {
                    add_str(t_2.p(), c"k".p(), {
                        camelify_string(t.p(), f.name_and_type.name.p());
                        t.live()
                    });
                    t_2.live()
                },
                c"Offset".p(),
            );
        }
        let _field = rt::guard(field.p());
        let mut field_end = rt::room!(string);
        add_string_copy(field_end.p(), field.p(), c"End".p());
        let _field_end = rt::guard(field_end.p());
        print_str(
            print_string(
                print_str(print_string(print_str(self.hdr, c"  static constexpr int ".p()), field.p()), c" = ".p()),
                self.previous_field_end.p(),
            ),
            c";\n".p(),
        );
        print_str(
            print_string(
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(self.hdr, c"  static constexpr int ".p()), field_end.p()),
                            c" = ".p(),
                        ),
                        field.p(),
                    ),
                    c" + ".p(),
                ),
                size_string,
            ),
            c" - 1;\n".p(),
        );
        {
            rt::temp!(t, string);
            self.previous_field_end.assign_move({
                add_string_copy(t.p(), field_end.p(), c" + 1".p());
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn write_field_offset_getter(&self, f: Ptr<Field>) {
        // A static constexpr int is more convenient than a getter if the offset is
        // known.
        // DCHECK(!f.offset.has_value());
        // Only reached for fields with runtime-computed (conditional-slice)
        // offsets -- e.g. ScopeInfo's `module_variable_count?` or indexed
        // fields whose length is a flag-controlled Smi.
        //
        // For a cpp-layout class the getter Torque would emit here is a
        // method on `TorqueGeneratedFoo<D, P>`, which @cppObjectLayoutDefinition
        // strips. The hand-rolled C++ side provides its own Foo...Offset()
        // accessors (see e.g. module_variable_count_offset in scope-info.cc), so
        // we simply skip emission.
        if self.for_cpp_object_layout {
            return;
        }
        let mut function_name = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string(
                function_name.p(),
                {
                    camelify_string(t.p(), f.name_and_type.name.p());
                    t.live()
                },
                c"Offset".p(),
            );
        }
        let _function_name = rt::guard(function_name.p());
        rt::scoped!(vector<TemplateParameter, allocator<TemplateParameter>>, params = vector::<TemplateParameter, allocator<TemplateParameter>>::from_initializer_list_initializer_list_2(initializer_list::<TemplateParameter>::of(&rt::scoped([TemplateParameter::new(Ptr::to(&mut rt::scoped(string::with_value(c"D".p(), rt::zeroed!(allocator<i8>))).0)), TemplateParameter::new(Ptr::to(&mut rt::scoped(string::with_value(c"P".p(), rt::zeroed!(allocator<i8>))).0))]).0)));
        rt::scoped!(
            Class,
            owner = Class::with_template_parameters(
                Ptr::to(&mut rt::scoped(vector::new_move(params.p())).0),
                Ptr::to(&mut rt::scoped(string::new_copy(self.gen_name.p())).0)
            )
        );
        rt::local!(getter, Function);
        Function::default_getter(
            getter,
            Ptr::to(&mut rt::scoped(string::with_value(c"int".p(), rt::zeroed!(allocator<i8>))).0),
            owner.p(),
            Ptr::to(&mut rt::scoped(string::new_copy(function_name.p())).0),
        );
        let _getter = rt::guard(getter);
        getter.print_declaration(self.hdr, Function::AUTOMATIC_INDENTATION);
        {
            rt::temp!(t, function<*const __policy_storage, *mut ostream>);
            rt::ok!(getter.print_definition(
                self.inl,
                {
                    t.p().construct(WriteFieldOffsetGetterClosure { this_: self.p(), f });
                    t.live()
                },
                0
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteFieldOffsetGetterClosure {
    pub this_: Ptr<ClassFieldOffsetGenerator>,
    pub f: Ptr<Field>,
}

impl WriteFieldOffsetGetterClosure {
    #[inline]
    pub unsafe fn call(&self, stream: Ptr<ostream>) {
        // Item 1 in a flattened slice is the offset.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_str(stream, c"  return static_cast<int>(std::get<1>(".p()), {
                    Callable::prefix_name_for_cc_output(t_2.p(), {
                        self.this_.type_.get_slice_macro_name(t.p(), self.f);
                        t.live()
                    });
                    t_2.live()
                }),
                c"(*static_cast<const D*>(this))));\n".p(),
            );
        }
    }
}

impl ClassFieldOffsetGenerator {
    #[inline]
    pub unsafe fn write_marker(&self, marker: Ptr<string>) {
        print_str(
            print_string(
                print_str(print_string(print_str(self.hdr, c"  static constexpr int ".p()), marker), c" = ".p()),
                self.previous_field_end.p(),
            ),
            c";\n".p(),
        );
    }

    #[inline]
    pub unsafe fn first_field_start(
        ret: Ptr<string>,
        type_: Ptr<ClassType>,
        parent: Ptr<ClassType>,
        use_templates: bool,
    ) {
        rt::scoped!(
            string,
            parent_name = if use_templates {
                string::with_value(c"P".p(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(parent.name())
            }
        );
        if type_.is_layout_defined_in_cpp() {
            if !parent.is_null() {
                let packed_size: optional_2<usize> = rt::ok!(parent.size()).single_value();
                if packed_size.to_bool() {
                    to_string_usize(ret.raw(), *packed_size.deref_mut());
                    return;
                }
            }
            {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"sizeof(".p(), parent_name.p());
                        t.live()
                    },
                    c")".p(),
                );
            }
            return;
        }
        if !parent.is_null() && parent.is_shape() {
            add_string_copy(ret, parent_name.p(), c"::kSize".p());
            return;
        }
        add_string_copy(ret, parent_name.p(), c"::kHeaderSize".p());
    }
}

pub static CLASS_FIELD_OFFSET_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque12_GLOBAL__N_125ClassFieldOffsetGeneratorE",
        FIELD_OFFSETS_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldOffsetGeneratorVtable {
    pub write_field: unsafe fn(*mut ClassFieldOffsetGenerator, *const Field, *const string),
    pub write_field_offset_getter: unsafe fn(*mut ClassFieldOffsetGenerator, *const Field),
    pub write_marker: unsafe fn(*mut ClassFieldOffsetGenerator, *const string),
    pub destroy: unsafe fn(*mut ClassFieldOffsetGenerator),
    pub delete: unsafe fn(*mut ClassFieldOffsetGenerator),
}

impl rt::Destroy for ClassFieldOffsetGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassFieldOffsetGenerator) { ClassFieldOffsetGenerator::destroy(&*this) }
}

pub static CLASS_FIELD_OFFSET_GENERATOR_VTABLE: rt::Const<(rt::VTable<ClassFieldOffsetGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CLASS_FIELD_OFFSET_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ClassFieldOffsetGeneratorVtable {
            write_field: |p0, p1, p2| unsafe { (*p0).write_field(Ptr::new(p1), Ptr::new(p2)) },
            write_field_offset_getter: |p0, p1| unsafe { (*p0).write_field_offset_getter(Ptr::new(p1)) },
            write_marker: |p0, p1| unsafe { (*p0).write_marker(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

pub static WRITE_FIELD_OFFSET_GETTER_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque12_GLOBAL__N_125ClassFieldOffsetGenerator22WriteFieldOffsetGetterERKNS1_5FieldEEUlRNSt4__Cr13basic_ostreamIcNS7_11char_traitsIcEEEEE_"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppClassGenerator {
    pub type_: Ptr<ClassType>,
    pub name: string,
    pub gen_name: string,
    pub impl_: Ptr<ostream>,
}

impl CppClassGenerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.gen_name.destroy();
        self.name.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, type_: Ptr<ClassType>, impl_: Ptr<ostream>) {
        self.m().type_ = type_;
        self.m().name = string::new_copy(type_.name());

        add_str_copy(self.gen_name.p(), c"TorqueGenerated".p(), self.name.p());
        self.m().impl_ = impl_;
    }
}

impl rt::Destroy for CppClassGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppClassGenerator) { CppClassGenerator::destroy(&*this) }
}

impl CppClassGenerator {
    pub unsafe fn generate_cpp_object_layout_definition_asserts(&self) {
        print_str(
            print_string(
                print_str(
                    print_str(
                        print_source_position(print_str(self.impl_, c"// Definition ".p()), self.position()),
                        c"\n".p(),
                    ),
                    c"class ".p(),
                ),
                self.gen_name.p(),
            ),
            c"Asserts {\n".p(),
        );
        rt::scoped!(
            ClassFieldOffsetGenerator,
            g = rt::ok!(ClassFieldOffsetGenerator::new(
                self.impl_,
                self.impl_,
                self.type_,
                Ptr::to(&mut rt::scoped(string::new_copy(self.gen_name.p())).0),
                self.type_.get_super_class(),
                /* use_templates= */ false,
                /* for_cpp_object_layout= */ true
            ))
        );
        let mut first_indexed_field_emitted = false;
        let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!(self.type_.fields());
        for f in rt::each(range.begin().__i, range.end().__i) {
            rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            scope.construct(f.pos.p());
            let _scope = rt::guard(scope);
            // For cpp-layout classes a single FLEXIBLE_ARRAY_MEMBER represents the
            // first variable-length tail. Subsequent variable-length fields share
            // that tail (with dynamic offsets), so don't attempt to generate their
            // constexpr offsets or verifier static_asserts.
            if f.index.base.has_value_2() && !f.index_is_constant {
                if first_indexed_field_emitted {
                    continue;
                }
                first_indexed_field_emitted = true;
            }
            rt::ok!(g.record_offset_for(f));
        }
        rt::ok!(g.finish());
        print_str(self.impl_, c"\n".p());
        first_indexed_field_emitted = false;
        let range_2: Ptr<vector<Field, allocator<Field>>> = rt::ok!(self.type_.fields());
        for f in rt::each(range_2.begin().__i, range_2.end().__i) {
            // Fields with conditional (runtime-computed) offsets have no Torque-
            // generated kFooOffset constant, so there's nothing to assert against
            // the C++ layout. They are asserted at runtime via DCHECKs in the
            // hand-rolled conditional-slice accessors.
            if !f.offset.has_value() {
                continue;
            }
            // Struct-typed fields are split into their component members in C++
            // (for example PositionInfo -> position_info_start,
            // position_info_end), so there's no single member to take offsetof
            // of.
            if f.name_and_type.type_.is_struct_type() {
                continue;
            }
            let is_indexed = f.index.base.has_value_2() && !f.index_is_constant;
            if is_indexed {
                if first_indexed_field_emitted {
                    continue;
                }
                first_indexed_field_emitted = true;
            }
            let mut field_offset = rt::room!(string);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_string(
                    field_offset.p(),
                    {
                        add_str(t_2.p(), c"k".p(), {
                            camelify_string(t.p(), f.name_and_type.name.p());
                            t.live()
                        });
                        t_2.live()
                    },
                    c"Offset".p(),
                );
            }
            let _field_offset = rt::guard(field_offset.p());
            let mut cpp_field_offset = rt::room!(string);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                if is_indexed {
                    add_string(
                        cpp_field_offset.p(),
                        {
                            add_str_copy(t.p(), c"OFFSET_OF_DATA_START(".p(), self.name.p());
                            t.live()
                        },
                        c")".p(),
                    );
                } else {
                    add_string(
                        cpp_field_offset.p(),
                        {
                            add_string_string_copy(
                                t_4.p(),
                                {
                                    add_string(
                                        t_3.p(),
                                        {
                                            add_str_copy(t_2.p(), c"offsetof(".p(), self.name.p());
                                            t_2.live()
                                        },
                                        c", ".p(),
                                    );
                                    t_3.live()
                                },
                                f.name_and_type.name.p(),
                            );
                            t_4.live()
                        },
                        c"_)".p(),
                    );
                }
            }
            let _cpp_field_offset = rt::guard(cpp_field_offset.p());
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    print_string(
                                                        print_str(
                                                            print_string(
                                                                print_str(self.impl_, c"  static_assert(".p()),
                                                                field_offset.p(),
                                                            ),
                                                            c" == ".p(),
                                                        ),
                                                        cpp_field_offset.p(),
                                                    ),
                                                    c",\n".p(),
                                                ),
                                                c"                \"Value of ".p(),
                                            ),
                                            self.name.p(),
                                        ),
                                        c"::".p(),
                                    ),
                                    field_offset.p(),
                                ),
                                c" defined in Torque and offset of field ".p(),
                            ),
                            self.name.p(),
                        ),
                        c"::".p(),
                    ),
                    f.name_and_type.name.p(),
                ),
                c" in C++ do not match\");\n".p(),
            );
        }
        if !self.type_.is_abstract() && rt::ok!(self.type_.has_static_size()) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                print_string(self.impl_, {
                    add_string(
                        t_6.p(),
                        {
                            add_string_string_copy(
                                t_5.p(),
                                {
                                    add_string(
                                        t_4.p(),
                                        {
                                            add_string_string_copy(
                                                t_3.p(),
                                                {
                                                    add_string(
                                                        t_2.p(),
                                                        {
                                                            add_str_copy(
                                                                t.p(),
                                                                c"  static_assert(kSize <= sizeof(".p(),
                                                                self.name.p(),
                                                            );
                                                            t.live()
                                                        },
                                                        c") && sizeof(".p(),
                                                    );
                                                    t_2.live()
                                                },
                                                self.name.p(),
                                            );
                                            t_3.live()
                                        },
                                        c") < kSize + alignof(".p(),
                                    );
                                    t_4.live()
                                },
                                self.name.p(),
                            );
                            t_5.live()
                        },
                        c"));\n".p(),
                    );
                    t_6.live()
                });
            }
        }
        print_str(self.impl_, c"};\n\n".p());
    }

    pub unsafe fn position(&self) -> SourcePosition { self.type_.get_position() }
}

impl ImplementationVisitor {
    pub unsafe fn generate_class_definitions(&self, output_directory: Ptr<string>) {
        rt::local!(forward_declarations, stringstream);
        forward_declarations.construct();
        let _forward_declarations = rt::guard(forward_declarations);
        rt::scoped!(
            string,
            forward_declarations_filename =
                string::with_value(c"class-forward-declarations.h".p(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::local!(include_guard, utils::IncludeGuardScope);
            include_guard.construct(
                forward_declarations.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut rt::scoped(string::new_copy(forward_declarations_filename.p())).0),
            );
            let _include_guard = rt::guard(include_guard);
            rt::local!(forward_declarations_namespaces, NamespaceScope);
            forward_declarations_namespaces.construct(
                forward_declarations.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _forward_declarations_namespaces = rt::guard(forward_declarations_namespaces);
            // Emit forward declarations. Several class types can share a
            // generated name, and the order TypeOracle creates them in follows
            // type resolution, which is not stable across host platforms. Sort
            // and deduplicate so the file only depends on the set of classes.
            rt::local!(generated_names, SetStringString);
            generated_names.construct();
            let _generated_names = rt::guard(generated_names);
            {
                rt::local!(range, vector<Ptr<ClassType>, allocator<Ptr<ClassType>>>);
                TypeOracle::get_classes(range);
                let _range = rt::guard(range);
                for type_ in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    position_activator.construct(Ptr::to(&mut type_.get_position()));
                    let _position_activator = rt::guard(position_activator);
                    {
                        rt::temp!(t, string);
                        generated_names.insert_string({
                            rt::ok!(type_.get_generated_t_node_type_name(t.p()));
                            t.live()
                        });
                    }
                }
            }
            {
                let begin: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> =
                    generated_names.begin_mut();
                let end: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = generated_names.end_mut();
                while ne_tree_const_iterator(begin, end) {
                    let name: Ptr<string> = begin.deref();
                    print_str(
                        print_string(
                            print_str(
                                forward_declarations.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"class ".p(),
                            ),
                            name,
                        ),
                        c";\n".p(),
                    );
                    begin.inc();
                }
            }
            {
                rt::local!(range, vector<Ptr<ClassType>, allocator<Ptr<ClassType>>>);
                TypeOracle::get_classes(range);
                let _range = rt::guard(range);
                for type_ in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    position_activator.construct(Ptr::to(&mut type_.get_position()));
                    let _position_activator = rt::guard(position_activator);
                    let streams: Ptr<PerFileStreams> = GlobalContext::generated_per_file(type_.attributed_to_file());
                    let implementation = streams
                        .class_definition_ccfile
                        .p()
                        .cast::<u8>()
                        .add(offset_of!(stringstream, vptr_16))
                        .cast::<ostream>();
                    if type_.should_generate_cpp_object_layout_definition_asserts() {
                        rt::local!(g, CppClassGenerator);
                        g.construct(type_, implementation);
                        let _g = rt::guard(g);
                        rt::ok!(g.generate_cpp_object_layout_definition_asserts());
                    }
                }
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.write_file(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), output_directory, c"/".p());
                            t.live()
                        },
                        forward_declarations_filename.p(),
                    );
                    t_2.live()
                },
                {
                    forward_declarations.str(t_3.p());
                    t_3.live()
                },
            );
        }
    }

    pub unsafe fn generate_enum_verifiers(&self, output_directory: Ptr<string>) {
        rt::scoped!(string, file_name = string::with_value(c"enum-verifiers".p(), rt::zeroed!(allocator<i8>)));
        rt::local!(cc_contents, stringstream);
        cc_contents.construct();
        let _cc_contents = rt::guard(cc_contents);
        {
            print_str(
                cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#include \"src/compiler/code-assembler.h\"\n".p(),
            );
            {
                let range: Ptr<SetCppInclude> = GlobalContext::cpp_includes();
                let begin: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> = range.begin();
                let end: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> = range.end();
                while ne_tree_const_iterator(begin, end) {
                    let include: Ptr<CppInclude> = begin.deref();
                    if include.csa_selected() {
                        {
                            rt::temp!(t, string);
                            print_str(
                                print_string(
                                    print_str(
                                        cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"#include ".p(),
                                    ),
                                    {
                                        string_literal_quote(t.p(), include.include_path.p());
                                        t.live()
                                    },
                                ),
                                c"\n".p(),
                            );
                        }
                    }
                    begin.inc();
                }
            }
            print_str(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            rt::local!(cc_namespaces, NamespaceScope);
            cc_namespaces.construct(
                cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _cc_namespaces = rt::guard(cc_namespaces);
            print_str(
                cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"class EnumVerifier {\n".p(),
            );
            {
                let range: Ptr<vector<EnumDescription, allocator<EnumDescription>>> =
                    GlobalContext::ast().enum_descriptions();
                for desc in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    rt::local!(alias_checks, stringstream);
                    alias_checks.construct();
                    let _alias_checks = rt::guard(alias_checks);
                    print_str(
                        print_source_position(
                            print_str(
                                print_string(
                                    print_str(
                                        cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"  // ".p(),
                                    ),
                                    desc.name.p(),
                                ),
                                c" (".p(),
                            ),
                            desc.pos,
                        ),
                        c")\n".p(),
                    );
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"  void VerifyEnum_".p(),
                                    ),
                                    desc.name.p(),
                                ),
                                c"(".p(),
                            ),
                            desc.constexpr_generates.p(),
                        ),
                        c" x) {\n    switch(x) {\n".p(),
                    );
                    {
                        for entry in rt::each(desc.entries.begin().__i, desc.entries.end().__i) {
                            if entry.alias_entry.empty() {
                                print_str(
                                    print_string(
                                        print_str(
                                            cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"      case ".p(),
                                        ),
                                        entry.name.p(),
                                    ),
                                    c": break;\n".p(),
                                );
                            } else {
                                // We don't add a case for this, because it aliases another entry, so
                                // we would have two cases for the same value.
                                print_str(
                                    print_string(
                                        print_str(
                                            print_string(
                                                print_str(
                                                    alias_checks
                                                        .cast::<u8>()
                                                        .add(offset_of!(stringstream, vptr_16))
                                                        .cast(),
                                                    c"    static_assert(".p(),
                                                ),
                                                entry.name.p(),
                                            ),
                                            c" == ".p(),
                                        ),
                                        entry.alias_entry.p(),
                                    ),
                                    c");\n".p(),
                                );
                            }
                        }
                    }
                    if desc.is_open {
                        print_str(
                            cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c"      default: break;\n".p(),
                        );
                    }
                    print_str(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"    }\n".p());
                    {
                        rt::temp!(t, string);
                        print_string(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                            alias_checks.str(t.p());
                            t.live()
                        });
                    }
                    print_str(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"  }\n\n".p());
                }
            }
            print_str(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"};\n".p());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            self.write_file(
                {
                    add_string(
                        t_3.p(),
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string_copy(t.p(), output_directory, c"/".p());
                                    t.live()
                                },
                                file_name.p(),
                            );
                            t_2.live()
                        },
                        c".cc".p(),
                    );
                    t_3.live()
                },
                {
                    cc_contents.str(t_4.p());
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn generate_exported_macros_assembler(&self, output_directory: Ptr<string>) {
        rt::scoped!(
            string,
            file_name = string::with_value(c"exported-macros-assembler".p(), rt::zeroed!(allocator<i8>))
        );
        rt::local!(h_contents, stringstream);
        h_contents.construct();
        let _h_contents = rt::guard(h_contents);
        rt::local!(cc_contents, stringstream);
        cc_contents.construct();
        let _cc_contents = rt::guard(cc_contents);
        rt::scoped!(vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>, h_rules = vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::new());
        rt::scoped!(vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>, cc_rules = vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::new());
        {
            rt::local!(include_guard, utils::IncludeGuardScope);
            {
                rt::temp!(t, string);
                include_guard.construct(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    add_string_copy(t.p(), file_name.p(), c".h".p());
                    t.live()
                });
            }
            let _include_guard = rt::guard(include_guard);
            print_str(
                h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#include \"src/compiler/code-assembler.h\"\n".p(),
            );
            print_str(
                h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#include \"src/execution/frames.h\"\n".p(),
            );
            print_str(
                h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#include \"torque-generated/csa-types.h\"\n".p(),
            );
            {
                let range: Ptr<SetCppInclude> = GlobalContext::cpp_includes();
                let begin: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> = range.begin();
                let end: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> = range.end();
                while ne_tree_const_iterator(begin, end) {
                    let include: Ptr<CppInclude> = begin.deref();
                    if include.csa_selected() {
                        {
                            rt::temp!(t, string);
                            print_str(
                                print_string(
                                    print_str(
                                        cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"#include ".p(),
                                    ),
                                    {
                                        string_literal_quote(t.p(), include.include_path.p());
                                        t.live()
                                    },
                                ),
                                c"\n".p(),
                            );
                        }
                    }
                    begin.inc();
                }
            }
            print_str(
                print_string(
                    print_str(
                        cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"#include \"torque-generated/".p(),
                    ),
                    file_name.p(),
                ),
                c".h\"\n".p(),
            );
            {
                rt::local!(range, vector<SourceId, allocator<SourceId>>);
                SourceFileMap::all_sources(range);
                let _range = rt::guard(range);
                for file in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        print_string(cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                            add_string(
                                t_3.p(),
                                {
                                    add_str(t_2.p(), c"#include \"torque-generated/".p(), {
                                        rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t.p(), file));
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c"-tq-csa.h\"\n".p(),
                            );
                            t_3.live()
                        });
                    }
                }
            }
            {
                rt::local!(h_namespaces, NamespaceScope);
                h_namespaces.construct(
                    h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                        ])
                        .0,
                    ),
                );
                let _h_namespaces = rt::guard(h_namespaces);
                rt::local!(cc_namespaces, NamespaceScope);
                cc_namespaces.construct(
                    cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                        ])
                        .0,
                    ),
                );
                let _cc_namespaces = rt::guard(cc_namespaces);
                print_str(print_str(print_str(print_str(print_str(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"class V8_EXPORT_PRIVATE TorqueGeneratedExportedMacrosAssembler {\n".p()), c" public:\n".p()), c"  explicit TorqueGeneratedExportedMacrosAssembler(compiler::CodeAssemblerState* state) : state_(state) {\n".p()), c"    USE(state_);\n".p()), c"  }\n".p());
                {
                    let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
                    for declarable in rt::each(range.begin().__i, range.end().__i) {
                        let mut macro_: Ptr<TorqueMacro> = TorqueMacro::dynamic_cast_mut(declarable.get());
                        if !(!macro_.is_null() && macro_.is_exported_to_csa()) {
                            continue;
                        }
                        rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                        position_activator.construct(Ptr::to(&mut macro_.position()));
                        let _position_activator = rt::guard(position_activator);
                        rt::scoped!(
                            Class,
                            assembler = Class::new(Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    c"TorqueGeneratedExportedMacrosAssembler".p(),
                                    rt::zeroed!(allocator<i8>)
                                ))
                                .0
                            ))
                        );
                        rt::scoped!(vector<string, allocator<string>>, generated_parameter_names = vector::<string, allocator<string>>::new());
                        rt::local!(f, Function);
                        rt::ok!(self.generate_function(
                            f,
                            assembler.p(),
                            macro_.readable_name(),
                            macro_.signature(),
                            macro_.parameter_names(),
                            false,
                            generated_parameter_names.p()
                        ));
                        let _f = rt::guard(f);
                        let ident_pos: SourcePosition = macro_.identifier_position();
                        if GlobalContext::has_kythe_inline_metadata() && ident_pos.source.is_valid() {
                            rt::scoped!(string, vname_sig = string::new_copy(macro_.external_name()));
                            rt::local!(vname_path, string);
                            kythe_source_file_path(vname_path, ident_pos.source);
                            let _vname_path = rt::guard(vname_path);
                            {
                                rt::temp!(t, ImplementationVisitorGenerateExportedMacrosAssemblerClosure);
                                rt::temp!(t_2, function_7<*mut ostream, usize>);
                                f.set_kythe_callback({
                                    t_2.p().construct_2::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(
                                        {
                                            *t.p().m() = ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
                                                h_contents,
                                                cc_contents,
                                                h_rules: h_rules.p(),
                                                cc_rules: cc_rules.p(),
                                                vname_sig: string::new_move(vname_sig.p()),
                                                vname_path: string::new_move(vname_path),
                                            };
                                            t.live()
                                        },
                                    );
                                    t_2.live()
                                });
                            }
                        }
                        f.print_declaration(
                            h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            Function::AUTOMATIC_INDENTATION,
                        );
                        {
                            rt::temp!(t, function<*const __policy_storage, *mut ostream>);
                            rt::ok!(f.print_definition(
                                cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                {
                                    t.p().construct(ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2 {
                                        macro_: macro_.p(),
                                        generated_parameter_names: generated_parameter_names.p(),
                                    });
                                    t.live()
                                },
                                0
                            ));
                        }
                    }
                }
                print_str(
                    print_str(
                        print_str(
                            h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                            c" private:\n".p(),
                        ),
                        c"  compiler::CodeAssemblerState* state_;\n".p(),
                    ),
                    c"};\n".p(),
                );
            }
            emit_kythe_inline_metadata(
                h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                h_rules.p(),
            );
        }
        emit_kythe_inline_metadata(
            cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            cc_rules.p(),
        );
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            self.write_file(
                {
                    add_string(
                        t_3.p(),
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string_copy(t.p(), output_directory, c"/".p());
                                    t.live()
                                },
                                file_name.p(),
                            );
                            t_2.live()
                        },
                        c".h".p(),
                    );
                    t_3.live()
                },
                {
                    h_contents.str(t_4.p());
                    t_4.live()
                },
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            self.write_file(
                {
                    add_string(
                        t_3.p(),
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string_copy(t.p(), output_directory, c"/".p());
                                    t.live()
                                },
                                file_name.p(),
                            );
                            t_2.live()
                        },
                        c".cc".p(),
                    );
                    t_3.live()
                },
                {
                    cc_contents.str(t_4.p());
                    t_4.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    pub h_contents: Ptr<stringstream>,
    pub cc_contents: Ptr<stringstream>,
    pub h_rules: Ptr<vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>>,
    pub cc_rules: Ptr<vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>>,
    pub vname_sig: string,
    pub vname_path: string,
}

impl ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            h_contents: other.h_contents,
            cc_contents: other.cc_contents,
            h_rules: other.h_rules,
            cc_rules: other.cc_rules,
            vname_sig: string::new_move(other.vname_sig.p()),
            vname_path: string::new_move(other.vname_path.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            h_contents: other.h_contents,
            cc_contents: other.cc_contents,
            h_rules: other.h_rules,
            cc_rules: other.cc_rules,
            vname_sig: string::new_copy(other.vname_sig.p()),
            vname_path: string::new_copy(other.vname_path.p()),
        }
    }

    #[inline]
    pub unsafe fn call(&self, stream: Ptr<ostream>, begin: usize, end: usize) {
        if stream == self.h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, KytheInlineMetadata);
                self.h_rules.push_back_move_5({
                    KytheInlineMetadata::generates(
                        t_3.p(),
                        begin,
                        end,
                        {
                            *t.p().m() = string::new_copy(self.vname_sig.p());
                            t.live()
                        },
                        {
                            *t_2.p().m() = string::new_copy(self.vname_path.p());
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
        } else if stream == self.cc_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, KytheInlineMetadata);
                self.cc_rules.push_back_move_5({
                    KytheInlineMetadata::generates(
                        t_3.p(),
                        begin,
                        end,
                        {
                            *t.p().m() = string::new_copy(self.vname_sig.p());
                            t.live()
                        },
                        {
                            *t_2.p().m() = string::new_copy(self.vname_path.p());
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.vname_path.destroy();
        self.vname_sig.destroy();
    }
}

impl rt::Destroy for ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure) {
        ImplementationVisitorGenerateExportedMacrosAssemblerClosure::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2 {
    pub macro_: Ptr<Ptr<TorqueMacro>>,
    pub generated_parameter_names: Ptr<vector<string, allocator<string>>>,
}

impl ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2 {
    #[inline]
    pub unsafe fn call(&self, stream: Ptr<ostream>) {
        print_str(print_string(print_str(stream, c"return ".p()), (*self.macro_).external_name()), c"(state_".p());
        for name in
            rt::each(self.generated_parameter_names.begin_mut().__i, self.generated_parameter_names.end_mut().__i)
        {
            print_string(print_str(stream, c", ".p()), name);
        }
        print_str(stream, c");".p());
    }
}

rt::forward!(ImplementationVisitorGenerateExportedMacrosAssemblerClosure as NewCopyGenerateExportedMacrosAssemblerClosure: new_copy(other: Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>) -> Self = Self::new_copy);

pub static IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque21ImplementationVisitor31GenerateExportedMacrosAssemblerERKNSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEE3$_1"));

pub static IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque21ImplementationVisitor31GenerateExportedMacrosAssemblerERKNSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEE3$_0"));

pub unsafe fn collect_all_fields(path: Ptr<string>, field: Ptr<Field>, result: Ptr<vector<string, allocator<string>>>) {
    if field.name_and_type.type_.struct_supertype().to_bool() {
        let mut next_path = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string(
                next_path.p(),
                {
                    add(t.p(), path, field.name_and_type.name.p());
                    t.live()
                },
                c".".p(),
            );
        }
        let _next_path = rt::guard(next_path.p());
        let struct_type: Ptr<StructType> = StructType::dynamic_cast(field.name_and_type.type_.cast());
        let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!(struct_type.fields());
        for inner_field in rt::each(range.begin().__i, range.end().__i) {
            rt::ok!(collect_all_fields(next_path.p(), inner_field, result));
        }
    } else {
        {
            rt::temp!(t, string);
            result.push_back_move_3({
                add(t.p(), path, field.name_and_type.name.p());
                t.live()
            });
        }
    }
}

impl ImplementationVisitor {
    pub unsafe fn generate_csa_types(&self, output_directory: Ptr<string>) {
        rt::scoped!(string, file_name = string::with_value(c"csa-types".p(), rt::zeroed!(allocator<i8>)));
        rt::local!(h_contents, stringstream);
        h_contents.construct();
        let _h_contents = rt::guard(h_contents);
        {
            rt::local!(include_guard, utils::IncludeGuardScope);
            {
                rt::temp!(t, string);
                include_guard.construct(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    add_string_copy(t.p(), file_name.p(), c".h".p());
                    t.live()
                });
            }
            let _include_guard = rt::guard(include_guard);
            print_str(
                h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#include \"src/compiler/code-assembler.h\"\n\n".p(),
            );
            rt::local!(h_namespaces, NamespaceScope);
            h_namespaces.construct(
                h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _h_namespaces = rt::guard(h_namespaces);
            // Generates headers for all structs in a topologically-sorted order, since
            // TypeOracle keeps them in the order of their resolution
            let range: Ptr<VectorAggregateType> = TypeOracle::get_aggregate_types();
            for type_ in rt::each(range.begin().__i, range.end().__i) {
                let struct_type: Ptr<StructType> = StructType::dynamic_cast_mut(type_.get().cast());
                if struct_type.is_null() {
                    continue;
                }
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                c"struct ".p(),
                            ),
                            {
                                struct_type.get_generated_type_name_impl(t.p());
                                t.live()
                            },
                        ),
                        c" {\n".p(),
                    );
                }
                {
                    let range_2: Ptr<vector<Field, allocator<Field>>> = rt::ok!(struct_type.fields());
                    for field in rt::each(range_2.begin().__i, range_2.end().__i) {
                        {
                            rt::temp!(t, string);
                            print_string(
                                print_str(
                                    h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"  ".p(),
                                ),
                                {
                                    rt::ok!(field.name_and_type.type_.get_generated_type_name(t.p()));
                                    t.live()
                                },
                            );
                        }
                        print_str(
                            print_string(
                                print_str(
                                    h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c" ".p(),
                                ),
                                field.name_and_type.name.p(),
                            ),
                            c";\n".p(),
                        );
                    }
                }
                print_str(
                    h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"\n  std::tuple<".p(),
                );
                let mut first = true;
                {
                    rt::local!(range_2, TypeVector);
                    rt::ok!(lower_type(range_2, struct_type.cast()));
                    let _range = rt::guard(range_2);
                    for lowered_type in rt::values(range_2.begin_mut().__i, range_2.end_mut().__i) {
                        if !first {
                            print_str(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                        }
                        first = false;
                        {
                            rt::temp!(t, string);
                            print_string(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                                rt::ok!(lowered_type.get_generated_type_name(t.p()));
                                t.live()
                            });
                        }
                    }
                }
                rt::scoped!(vector<string, allocator<string>>, all_fields = vector::<string, allocator<string>>::new());
                {
                    let range_2: Ptr<vector<Field, allocator<Field>>> = rt::ok!(struct_type.fields());
                    for field in rt::each(range_2.begin().__i, range_2.end().__i) {
                        rt::ok!(collect_all_fields(
                            Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    Ptr::new(rt::EMPTY.as_ptr()),
                                    rt::zeroed!(allocator<i8>)
                                ))
                                .0
                            ),
                            field,
                            all_fields.p()
                        ));
                    }
                }
                print_str(
                    h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"> Flatten() const {\n    return std::make_tuple(".p(),
                );
                print_comma_separated_list_string(
                    h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    all_fields.p(),
                );
                print_str(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c");\n".p());
                print_str(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"  }\n".p());
                print_str(h_contents.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"};\n".p());
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            self.write_file(
                {
                    add_string(
                        t_3.p(),
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string_copy(t.p(), output_directory, c"/".p());
                                    t.live()
                                },
                                file_name.p(),
                            );
                            t_2.live()
                        },
                        c".h".p(),
                    );
                    t_3.live()
                },
                {
                    h_contents.str(t_4.p());
                    t_4.live()
                },
            );
        }
    }
}

pub unsafe fn report_all_unused_macros() {
    let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
    for declarable in rt::each(range.begin().__i, range.end().__i) {
        if !declarable.arrow().is_macro() || declarable.arrow().is_extern_macro() {
            continue;
        }
        let macro_: Ptr<Macro> = Macro::cast(declarable.get());
        if macro_.is_used() {
            continue;
        }
        if macro_.is_torque_macro() && TorqueMacro::cast(macro_.cast()).is_exported_to_csa() {
            continue;
        }
        // TODO(gsps): Mark methods of generic structs used if they are used in any
        // instantiation
        let method: Ptr<Method> = Method::dynamic_cast(macro_.cast());
        if !method.is_null() {
            let struct_type: Ptr<StructType> = StructType::dynamic_cast_mut(method.aggregate_type().cast());
            if !struct_type.is_null() {
                if OptionalStorageBaseGenericType::has_value(&struct_type.get_specialized_from().base) {
                    continue;
                }
            }
        }
        rt::scoped!(vector<string, allocator<string>>, ignored_prefixes = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(&rt::scoped([string::with_value(c"Convert<".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"Cast<".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"FromConstexpr<".p(), rt::zeroed!(allocator<i8>))]).0)));
        rt::scoped!(string, name = string::new_copy(macro_.readable_name()));
        let ignore = starts_with_single_underscore(name.p())
            || any_of_2::<__wrap_iter<Ptr<string>>, _>(
                ignored_prefixes.begin_mut(),
                ignored_prefixes.end_mut(),
                ReportAllUnusedMacrosClosure { name: name.p() },
            );
        if !ignore {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    lint_3::<8, [i8; 17]>(
                        t.p(),
                        Ptr::new(rt::literal(b"Macro '\0")),
                        macro_.readable_name(),
                        Ptr::new(rt::literal(b"' is never used.\0")),
                    );
                    t.live()
                })
                .position(macro_.identifier_position());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportAllUnusedMacrosClosure {
    pub name: Ptr<string>,
}

impl ReportAllUnusedMacrosClosure {
    #[inline]
    pub unsafe fn call(&self, prefix: Ptr<string>) -> bool { string_starts_with(self.name, prefix) }
}
