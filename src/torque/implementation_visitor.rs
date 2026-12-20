// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/implementation-visitor.cc, src/torque/implementation-visitor.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::core_::builder;
use crate::experimental::redline::fast::scope::New;
use crate::imports::{base64_length_from_binary, binary_to_base64};
use crate::lib::map;
use crate::lib::algorithm::{any_of_3, find_ptr___wrap_iter_2, min_element};
use crate::lib::ctype::isspace;
use crate::lib::functional::{__policy_storage, equal_to, function, function_7};
use crate::lib::hash_table::{HashNodeIdentifier, __hash_const_iterator, __hash_node, __hash_node_destructor};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t5, setprecision};
use crate::lib::ios::{dec, hex};
use crate::lib::iterator::{__wrap_iter, back_inserter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    MapLocalValue, MapStringBasicStringString, MapVisitResult, __map_const_iterator, __map_iterator,
    eq_tree_const_iterator, ne,
};
use crate::lib::memory::{
    UniquePtrLocalValue, UniquePtrStringValueTypeTreeNodeLocalValue, allocator, default_delete, eq_x_const,
    make_unique_with_args_bindings_manager_ptr_ref, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::optional::{
    NULLOPT, OptionalFn_19, OptionalLocalLabel, OptionalMoveBaseBitField, OptionalMoveBaseCfgAssembler,
    OptionalMoveBaseIncludeGuardScope, OptionalMoveBaseLocationReference, OptionalMoveBaseUsizeTuple,
    OptionalMoveBaseVisitResult, OptionalStorageBaseClassFieldIndexInfo,
    OptionalStorageBaseGenericTypeSpecializationKey, OptionalStorageBaseLocationReference,
    OptionalStorageBaseSourcePosition, OptionalStorageBaseStringBasicString, OptionalStorageBaseVisitResult,
    OptionalStringBasicString, OptionalStringStack, OptionalTypePtrStack, __optional_destruct_base, optional,
    optional_2, swap,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::{SetCppInclude, SetSourceId, SetStringString};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{
    CharTraitsI8, HashString, add, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string,
    basic_string, eq, eq_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::simdutf::simdutf::BASE64_DEFAULT;
use crate::lib::tree::{
    TreeConstIteratorCppInclude, TreeConstIteratorSourceId, TreeConstIteratorStringBasicString,
    TreeConstIteratorStringValueTypeLocalValue, TreeConstIteratorStringValueTypeVisitResult,
    TreeIteratorStringBasicStringConst, TreeNodeI8CharTraitsString, __tree_node, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::tuple::{TupleStringBasicStringUsize, TupleStringRefUsize, get_1_tuple_ref, tie};
use crate::lib::unordered_map::{
    UnorderedMapIdentifier, UnorderedMapLocalLabel, UnorderedMapLocalValue, __hash_map_const_iterator,
    eq_hash_const_iterator, unordered_map,
};
use crate::lib::unordered_set::UnorderedSetMacro;
use crate::lib::utility::{
    PairGenericCallable, PairStringBasicStringConstLocalValue, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstVisitResult, make_pair_move_2, make_pair_ref, pair,
};
use crate::lib::vector::{
    VectorAggregateTypeUniquePtrAllocator, VectorBitField, VectorBitFieldStructType, VectorBlockPtrAllocator_2,
    VectorBuiltinPointerType, VectorClassType, VectorDeclarablePtrAllocator, VectorDeclarableUniquePtrAllocator,
    VectorElementOfImplCorpusTypeAllocator, VectorEnumDescription, VectorEnumDescriptionEntry,
    VectorExpressionPtrAllocator_2, VectorField, VectorGenericCallablePtrPairAllocator, VectorIdentifier_2,
    VectorKytheInlineMetadata, VectorLabelDeclaration, VectorLocalLabelBindingPtrAllocator, VectorLocalValue,
    VectorMethod, VectorNameAndExpression, VectorSignature, VectorSourceId, VectorStatementPtrAllocator_2,
    VectorStringAllocator, VectorTemplateParameter, VectorTorqueMacro, VectorTypeExpression, VectorTypePtrAllocator,
    VectorTypePtrOptionalAllocator, VectorVisitResult, vector,
};
use crate::opaque::{ValueTypeLocalValue, ValueTypeStringBasicStringConst, ValueTypeVisitResult, __hash_value_type};
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariableCurrentReturnValue, ContextualVariableLabelBindingsManager,
    ContextualVariableScope, ContextualVariableScopeCurrentReturnValue, ContextualVariableScopeLabelBindingsManager,
    ContextualVariableScopeValueBindingsManager, ContextualVariableValueBindingsManager,
};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{UNREACHABLE_CODE_MESSAGE, check, cmp_ne_impl_usize, unreachable, v8_fatal};
use crate::src::builtins::{builtins_array_gen, builtins_collections_gen};
use crate::src::torque::utils;
use crate::src::torque::ast::{
    AssertKind, AssertStatement, AssignmentExpression, AssumeTypeImpossibleExpression, Ast, AstNode, AstNodeKind,
    BlockStatement, BreakStatement, CallExpression, CallMethodExpression, ClassFieldIndexInfo, ConditionalExpression,
    ContinueStatement, DebugStatement, DebugStatementKind, DereferenceExpression, ElementAccessExpression, Expression,
    ExpressionStatement, FieldAccessExpression, FloatingPointLiteralExpression, ForLoopStatement,
    GenericCallableDeclaration, GotoStatement, Identifier, IdentifierExpression, IfStatement,
    IncrementDecrementExpression, IncrementDecrementOperator, IntegerLiteralExpression, IntrinsicCallExpression,
    LocationExpression, LogicalAndExpression, LogicalOrExpression, NewExpression, ReturnStatement, SpreadExpression,
    Statement, StatementExpression, StringLiteralExpression, StructExpression, THIS_PARAMETER_NAME, TailCallStatement,
    TryLabelExpression, TypeExpression, TypeswitchStatement, VarDeclarationStatement, WhileStatement, is_deferred,
    make_node_identifier_str,
};
use crate::src::torque::cc_generator::CCGenerator;
use crate::src::torque::cfg::{Block, CfgAssembler, CfgAssemblerScopedTemporaryBlock};
use crate::src::torque::constants::{FieldSynchronization, STATIC_ASSERT_MACRO_STRING, TORQUE_INTERNAL_NAMESPACE_STRING};
use crate::src::torque::copies::lib::algorithm::{replace_if, unique_copy};
use crate::src::torque::copies::lib::memory::{make_shared, make_unique_local_value};
use crate::src::torque::copies::src::base::logging::{cmp_eq_impl_type, cmp_eq_impl_visit_result};
use crate::src::torque::cpp_builder::{Class, File, Function, IncludeGuardScope, TemplateParameter};
use crate::src::torque::csa_generator::CSAGenerator;
use crate::src::torque::declarable::{
    Builtin, BuiltinKind, Callable, CallableVtable, CurrentScope, Declarable, DeclarableKind, ExternConstant,
    ExternMacro, GenericCallable, GenericDeclarableVtable, Intrinsic, Macro, Method, Namespace, NamespaceConstant,
    OutputType, QualifiedName, RuntimeFunction, Scope, TorqueMacro, TypeAlias, Value, print_callable,
    print_qualified_name,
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
    LabelDeclaration, ParameterTypes, Signature, SpecializationKey, StructType, TopType, Type, TypeBase, TypeVtable,
    VisitResult, VisitResultVector, is_assignable_from, lower_parameter_types, lower_type, lowered_slot_count,
    print_signature, print_type, print_type_ptr, project_struct_field, size_of_, subtract_type,
};
use crate::src::torque::utils::{
    BottomOffset, ListPrintAdaptorTypePrintListClosure, MessageBuilder, NamespaceScope, NullOStream, ResidueClass,
    Stack, StackRange, TorqueAbortCompilation, camelify_string, capify_string_with_underscores, error, error_4,
    error_5, error_i8, error_i8_3, error_i8_4, error_i8_6, error_i8_7, lint_2, lint_3, lint_string_string_basic_string,
    print_comma_separated_list_list_type, print_comma_separated_list_string, print_list,
    replace_file_contents_if_different, report_error, report_error_3, report_error_4, report_error_5,
    report_error_i8_2, report_error_i8_4, report_error_i8_5, report_error_i8_6, report_error_type,
    report_error_type_ptr_vector_ref, report_error_type_type, starts_with_single_underscore, string_ends_with,
    string_literal_quote, string_literal_unquote, string_starts_with, to_string_source_position, underlinify_path,
};
use crate::third_party::libc__::src::src::string;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

/// LocationReference is the representation of an l-value, so a value that might
/// allow for assignment. For uniformity, this class can also represent
/// unassignable temporaries. Assignable values fall in two categories:
///   - stack ranges that represent mutable variables, including structs.
///   - field or element access expressions that generate operator calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationReference {
    pub variable: optional_2<VisitResult, OptionalMoveBaseVisitResult>,
    pub temporary: optional_2<VisitResult, OptionalMoveBaseVisitResult>,
    pub temporary_description: OptionalStringBasicString,
    pub heap_reference: optional_2<VisitResult, OptionalMoveBaseVisitResult>,
    pub heap_reference_synchronization: FieldSynchronization,
    pub heap_slice: optional_2<VisitResult, OptionalMoveBaseVisitResult>,
    pub eval_function: OptionalStringBasicString,
    pub assign_function: OptionalStringBasicString,
    pub call_arguments: VisitResultVector,
    pub binding: optional<*mut Binding<LocalValue>>,
    /// The location of the bitfield struct that contains this bitfield, if this
    /// reference is a bitfield access. Uses a shared_ptr so that LocationReference
    /// is copyable, allowing us to set this field equal to a copy of a
    /// stack-allocated LocationReference.
    pub bit_field_struct: shared_ptr<LocationReference, *const LocationReference>,
    pub bit_field: optional_2<BitField, OptionalMoveBaseBitField>,
}

impl LocationReference {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_copy(
            &raw mut (*this).variable,
            &raw const (*p1).variable,
        );

        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_copy(
            &raw mut (*this).temporary,
            &raw const (*p1).temporary,
        );

        OptionalStringBasicString::construct_copy(
            &raw mut (*this).temporary_description,
            &raw const (*p1).temporary_description,
        );

        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_copy(
            &raw mut (*this).heap_reference,
            &raw const (*p1).heap_reference,
        );

        (*this).heap_reference_synchronization = (*p1).heap_reference_synchronization;
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_copy(
            &raw mut (*this).heap_slice,
            &raw const (*p1).heap_slice,
        );

        OptionalStringBasicString::construct_copy(&raw mut (*this).eval_function, &raw const (*p1).eval_function);

        OptionalStringBasicString::construct_copy(&raw mut (*this).assign_function, &raw const (*p1).assign_function);

        VisitResultVector::construct_copy(&raw mut (*this).call_arguments, &raw const (*p1).call_arguments);

        (*this).binding = (*p1).binding;
        (*this).bit_field_struct = shared_ptr::<Self, *const Self>::new_copy((*p1).bit_field_struct);

        optional_2::<BitField, OptionalMoveBaseBitField>::construct_copy(
            &raw mut (*this).bit_field,
            &raw const (*p1).bit_field,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_move_optional_move_4(
            &raw mut (*this).variable,
            &raw mut (*p1).variable,
        );
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_move_optional_move_4(
            &raw mut (*this).temporary,
            &raw mut (*p1).temporary,
        );
        OptionalStringBasicString::construct_move(
            &raw mut (*this).temporary_description,
            &raw mut (*p1).temporary_description,
        );
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_move_optional_move_4(
            &raw mut (*this).heap_reference,
            &raw mut (*p1).heap_reference,
        );
        (*this).heap_reference_synchronization = (*p1).heap_reference_synchronization;
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::construct_move_optional_move_4(
            &raw mut (*this).heap_slice,
            &raw mut (*p1).heap_slice,
        );
        OptionalStringBasicString::construct_move(&raw mut (*this).eval_function, &raw mut (*p1).eval_function);
        OptionalStringBasicString::construct_move(&raw mut (*this).assign_function, &raw mut (*p1).assign_function);
        (*this).call_arguments = VisitResultVector::new_move(&raw mut (*p1).call_arguments);
        (*this).binding = (*p1).binding;
        (*this).bit_field_struct = shared_ptr::<Self, *const Self>::new_move_move(&raw mut (*p1).bit_field_struct);
        optional_2::<BitField, OptionalMoveBaseBitField>::construct_move_optional_move_4(
            &raw mut (*this).bit_field,
            &raw mut (*p1).bit_field,
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_move_optional_move(
            &raw mut (*this).variable,
            &raw mut (*p1).variable,
        );
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_move_optional_move(
            &raw mut (*this).temporary,
            &raw mut (*p1).temporary,
        );
        OptionalStringBasicString::assign_move_string_basic_string(
            &raw mut (*this).temporary_description,
            &raw mut (*p1).temporary_description,
        );
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_move_optional_move(
            &raw mut (*this).heap_reference,
            &raw mut (*p1).heap_reference,
        );
        (*this).heap_reference_synchronization = (*p1).heap_reference_synchronization;
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_move_optional_move(
            &raw mut (*this).heap_slice,
            &raw mut (*p1).heap_slice,
        );
        OptionalStringBasicString::assign_move_string_basic_string(
            &raw mut (*this).eval_function,
            &raw mut (*p1).eval_function,
        );
        OptionalStringBasicString::assign_move_string_basic_string(
            &raw mut (*this).assign_function,
            &raw mut (*p1).assign_function,
        );
        VisitResultVector::assign_move(&raw mut (*this).call_arguments, &raw mut (*p1).call_arguments);
        (*this).binding = (*p1).binding;
        shared_ptr::<Self, *const Self>::assign_move(
            &raw mut (*this).bit_field_struct,
            &raw mut (*p1).bit_field_struct,
        );
        optional_2::<BitField, OptionalMoveBaseBitField>::assign_move_optional_move(
            &raw mut (*this).bit_field,
            &raw mut (*p1).bit_field,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<BitField, OptionalMoveBaseBitField>::destroy(&raw mut (*this).bit_field);
        shared_ptr::<Self, *const Self>::destroy(&raw mut (*this).bit_field_struct);
        VisitResultVector::destroy(&raw mut (*this).call_arguments);
        OptionalStringBasicString::destroy(&raw mut (*this).assign_function);
        OptionalStringBasicString::destroy(&raw mut (*this).eval_function);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::destroy(&raw mut (*this).heap_slice);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::destroy(&raw mut (*this).heap_reference);
        OptionalStringBasicString::destroy(&raw mut (*this).temporary_description);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::destroy(&raw mut (*this).temporary);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::destroy(&raw mut (*this).variable);
    }
}

impl json_parser::ConstructCopy<*const LocationReference, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for LocationReference
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { LocationReference::construct_copy(this, p1) }
}

impl json_parser::ConstructCopy<*mut LocationReference, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for LocationReference
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { LocationReference::construct_move(this, p1) }
}

impl AssignMove<*mut LocationReference, (), ()> for LocationReference {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { LocationReference::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LocationReference::destroy(this) }
}

impl LocationReference {
    /// An assignable stack range.
    #[inline]
    pub unsafe fn variable_access(
        ret: *mut Self,
        variable: *mut VisitResult,
        binding: optional<*mut Binding<LocalValue>>,
    ) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(&raw mut (*ret).variable, variable);
        (*ret).binding = binding;
        core::mem::forget(_result);
    }

    /// An unassignable value. {description} is only used for error messages.
    #[inline]
    pub unsafe fn temporary_with_temporary(
        ret: *mut Self,
        temporary: *mut VisitResult,
        description: *mut basic_string<i8>,
    ) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(&raw mut (*ret).temporary, temporary);
        OptionalStringBasicString::assign_v_3::<*mut basic_string<i8>>(
            &raw mut (*ret).temporary_description,
            description,
        );
        core::mem::forget(_result);
    }

    /// A heap reference, that is, a tagged value and an offset to encode an inner
    /// pointer.
    #[inline]
    pub unsafe fn heap_reference_with_heap_reference(
        ret: *mut Self,
        heap_reference: *mut VisitResult,
        synchronization: FieldSynchronization,
    ) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(
            &raw mut (*ret).heap_reference,
            heap_reference,
        );
        (*ret).heap_reference_synchronization = synchronization;
        core::mem::forget(_result);
    }

    /// A reference to an array on the heap. That is, a tagged value, an offset to
    /// encode an inner pointer, and the number of elements.
    #[inline]
    pub unsafe fn heap_slice_with_heap_slice(ret: *mut Self, heap_slice: *mut VisitResult) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(&raw mut (*ret).heap_slice, heap_slice);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn array_access(ret: *mut Self, base: *mut VisitResult, offset: *mut VisitResult) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            OptionalStringBasicString::assign_v_3::<*mut basic_string<i8>>(&raw mut (*ret).eval_function, {
                <basic_string<i8>>::construct_with_s(t.p(), c"[]".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            OptionalStringBasicString::assign_v_3::<*mut basic_string<i8>>(&raw mut (*ret).assign_function, {
                <basic_string<i8>>::construct_with_s(t.p(), c"[]=".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        {
            rt::temp!(t, [VisitResult; 2]);
            rt::temp!(t_2, VisitResultVector);
            VisitResultVector::assign_move(&raw mut (*ret).call_arguments, {
                VisitResultVector::construct(
                    t_2.p(),
                    initializer_list::<VisitResult> {
                        __begin: {
                            {
                                let a = t.p() as *mut VisitResult;
                                VisitResult::construct_copy(a, base);

                                VisitResult::construct_copy(a.add(1), offset);
                            }
                            t.live()
                        } as *const VisitResult,
                        __size: 2,
                    },
                );
                t_2.live()
            });
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn field_access(ret: *mut Self, object: *mut VisitResult, fieldname: *mut basic_string<i8>) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            OptionalStringBasicString::assign_v_3::<*mut basic_string<i8>>(&raw mut (*ret).eval_function, {
                add_str(t.p(), c".".as_ptr(), fieldname);
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            OptionalStringBasicString::assign_v_3::<*mut basic_string<i8>>(&raw mut (*ret).assign_function, {
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c".".as_ptr(), fieldname);
                        t.live()
                    },
                    c"=".as_ptr(),
                );
                t_2.live()
            });
        }
        {
            rt::temp!(t, [VisitResult; 1]);
            rt::temp!(t_2, VisitResultVector);
            VisitResultVector::assign_move(&raw mut (*ret).call_arguments, {
                VisitResultVector::construct(
                    t_2.p(),
                    initializer_list::<VisitResult> {
                        __begin: {
                            let a = t.p() as *mut VisitResult;
                            VisitResult::construct_copy(a, object);
                            t.live()
                        } as *const VisitResult,
                        __size: 1,
                    },
                );
                t_2.live()
            });
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn bit_field_access(ret: *mut Self, object: *const Self, field: *mut BitField) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        shared_ptr::<Self, *const Self>::assign_shared_ptr_move::<Self>(
            &raw mut (*ret).bit_field_struct,
            &mut rt::scoped(make_shared(object)).0,
        );
        optional_2::<BitField, OptionalMoveBaseBitField>::assign_v_move_2(&raw mut (*ret).bit_field, field);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn is_const(this: *const Self) -> bool {
        if Self::is_heap_reference(this) {
            let mut is_const = false;
            let success: bool = rt::ok!(TypeOracle::match_reference_generic(
                VisitResult::type_(Self::heap_reference(this)),
                &raw mut is_const
            ))
            .base
            .base
            .base
            .base
            .base
            .has_value();
            check!(success, c"success");
            return is_const;
        }
        Self::is_temporary(this)
    }

    #[inline]
    pub unsafe fn is_variable_access(this: *const Self) -> bool {
        OptionalStorageBaseVisitResult::has_value_2(&raw const (*this).variable.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn variable(this: *const Self) -> *const VisitResult {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_3(&raw const (*this).variable)
    }

    #[inline]
    pub unsafe fn is_temporary(this: *const Self) -> bool {
        OptionalStorageBaseVisitResult::has_value_2(&raw const (*this).temporary.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn temporary(this: *const Self) -> *const VisitResult {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_3(&raw const (*this).temporary)
    }

    #[inline]
    pub unsafe fn is_heap_reference(this: *const Self) -> bool {
        OptionalStorageBaseVisitResult::has_value_2(&raw const (*this).heap_reference.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn heap_reference(this: *const Self) -> *const VisitResult {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_3(&raw const (*this).heap_reference)
    }

    #[inline]
    pub unsafe fn heap_reference_synchronization(this: *const Self) -> FieldSynchronization {
        (*this).heap_reference_synchronization
    }

    #[inline]
    pub unsafe fn is_heap_slice(this: *const Self) -> bool {
        OptionalStorageBaseVisitResult::has_value_2(&raw const (*this).heap_slice.base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn heap_slice(this: *const Self) -> *const VisitResult {
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_3(&raw const (*this).heap_slice)
    }

    #[inline]
    pub unsafe fn is_bit_field_access(this: *const Self) -> bool {
        let is_bitfield_access: bool =
            !eq_x_const::<Self>((*this).bit_field_struct, std::ptr::null_mut::<rt::c_void>());
        is_bitfield_access
    }

    #[inline]
    pub unsafe fn bit_field_struct_location(this: *const Self) -> *const Self { (*this).bit_field_struct.deref() }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> *const BitField {
        optional_2::<BitField, OptionalMoveBaseBitField>::deref_3(&raw const (*this).bit_field)
    }

    #[inline]
    pub unsafe fn referenced_type(this: *const Self) -> optional<*const Type> {
        if Self::is_heap_reference(this) {
            return optional::from_v(*optional::<*const Type>::deref_mut_3(&mut rt::ok!(
                TypeOracle::match_reference_generic(
                    VisitResult::type_(Self::heap_reference(this)),
                    std::ptr::null_mut::<bool>()
                )
            )));
        }
        if Self::is_heap_slice(this) {
            let mut type_: optional<*const Type> = Type::match_unary_generic(
                VisitResult::type_(Self::heap_slice(this)),
                rt::ok!(TypeOracle::get_mutable_slice_generic()),
            );
            if type_.to_bool() {
                return optional::from_v_ref(*optional::<*const Type>::deref_mut(&raw mut type_));
            }
            return Type::match_unary_generic(
                VisitResult::type_(Self::heap_slice(this)),
                rt::ok!(TypeOracle::get_const_slice_generic()),
            );
        }
        if Self::is_bit_field_access(this) {
            return optional::from_v_2(
                (*optional_2::<BitField, OptionalMoveBaseBitField>::arrow_2(&raw const (*this).bit_field))
                    .name_and_type
                    .type_,
            );
        }
        if Self::is_variable_access(this) || Self::is_heap_slice(this) || Self::is_temporary(this) {
            return optional::from_v(VisitResult::type_(Self::get_visit_result(this)));
        }
        optional::from_nullopt_t_nullopt_t_2(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_visit_result(this: *const Self) -> *const VisitResult {
        if Self::is_variable_access(this) {
            return Self::variable(this);
        }
        if Self::is_heap_slice(this) {
            return Self::heap_slice(this);
        }
        Self::temporary(this)
    }

    /// For error reporting.
    #[inline]
    pub unsafe fn temporary_description(this: *const Self) -> *const basic_string<i8> {
        OptionalStringBasicString::deref(&raw const (*this).temporary_description)
    }

    #[inline]
    pub unsafe fn is_call_access(this: *const Self) -> bool {
        let is_call_access: bool = OptionalStorageBaseStringBasicString::has_value_2(
            &raw const (*this).eval_function.base.base.base.base.base,
        );
        is_call_access
    }

    #[inline]
    pub unsafe fn call_arguments(this: *const Self) -> *const VisitResultVector { &raw const (*this).call_arguments }

    #[inline]
    pub unsafe fn eval_function(this: *const Self) -> *const basic_string<i8> {
        OptionalStringBasicString::deref(&raw const (*this).eval_function)
    }

    #[inline]
    pub unsafe fn assign_function(this: *const Self) -> *const basic_string<i8> {
        OptionalStringBasicString::deref(&raw const (*this).assign_function)
    }

    #[inline]
    pub unsafe fn binding(this: *const Self) -> optional<*mut Binding<LocalValue>> { (*this).binding }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).variable = optional_2::<VisitResult, OptionalMoveBaseVisitResult>::new();

        (*this).temporary = optional_2::<VisitResult, OptionalMoveBaseVisitResult>::new();

        (*this).temporary_description = OptionalStringBasicString::new();

        (*this).heap_reference = optional_2::<VisitResult, OptionalMoveBaseVisitResult>::new();

        (*this).heap_reference_synchronization = FieldSynchronization::None;
        (*this).heap_slice = optional_2::<VisitResult, OptionalMoveBaseVisitResult>::new();

        (*this).eval_function = OptionalStringBasicString::new();

        (*this).assign_function = OptionalStringBasicString::new();

        (*this).call_arguments = VisitResultVector::new();

        (*this).binding = optional::<*mut Binding<LocalValue>>::new_4();
        (*this).bit_field_struct = shared_ptr::<Self, *const Self>::new_2();

        (*this).bit_field = optional_2::<BitField, OptionalMoveBaseBitField>::new();
    }
}

impl rt::Destroy for LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocationReference) { LocationReference::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializerResults {
    pub names: VectorIdentifier_2,
    pub field_value_map: MapVisitResult,
}

impl InitializerResults {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).names = VectorIdentifier_2::new();
        MapVisitResult::construct(&raw mut (*this).field_value_map);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapVisitResult::destroy_10(&raw mut (*this).field_value_map);
        VectorIdentifier_2::destroy_3(&raw mut (*this).names);
    }
}

impl rt::Destroy for InitializerResults {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitializerResults) { InitializerResults::destroy(this) }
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
    pub unsafe fn construct(this: *mut Self) {
        MapVisitResult::construct(&raw mut (*this).array_lengths);
        MapVisitResult::construct(&raw mut (*this).offsets);
        (*this).size = VisitResult::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VisitResult::destroy(&raw mut (*this).size);
        MapVisitResult::destroy_10(&raw mut (*this).offsets);
        MapVisitResult::destroy_10(&raw mut (*this).array_lengths);
    }
}

impl rt::Destroy for LayoutForInitialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut LayoutForInitialization) { LayoutForInitialization::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsManager<T> {
    pub current_bindings:
        unordered_map<basic_string<i8>, optional<*mut Binding<T>>, HashString, equal_to<basic_string<i8>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> BindingsManager<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            current_bindings: unordered_map::<
                basic_string<i8>,
                optional<*mut Binding<T>>,
                HashString,
                equal_to<basic_string<i8>>,
            >::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unordered_map::<basic_string<i8>, optional<*mut Binding<T>>, HashString, equal_to<basic_string<i8>>>::destroy_5(
            &raw mut (*this).current_bindings,
        );
    }

    #[inline]
    pub unsafe fn try_lookup(this: *mut Self, name: *const basic_string<i8>) -> optional<*mut Binding<T>>
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<basic_string<i8>, optional<*mut Binding<T>>>,
                pair<basic_string<i8>, optional<*mut Binding<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<basic_string<i8>, optional<*mut Binding<T>>>,
                        pair<basic_string<i8>, optional<*mut Binding<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        if starts_with_single_underscore(name) {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw({
                        error_i8_6::<22, *const basic_string<i8>, 29, *const basic_string<i8>>(
                            t.p(),
                            rt::literal(b"Trying to reference '\0"),
                            name,
                            rt::literal(b"' which is marked as unused.\0"),
                        );
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let mut binding = *unordered_map::<
            basic_string<i8>,
            optional<*mut Binding<T>>,
            HashString,
            equal_to<basic_string<i8>>,
        >::index_string(&raw mut (*this).current_bindings, name);
        if binding.to_bool() {
            Binding::<T>::set_used(*optional::<*mut Binding<T>>::deref_mut(&raw mut binding));
        }
        binding
    }
}

impl<T: Copy> New for BindingsManager<T> {
    #[inline(always)]
    unsafe fn new() -> Self { BindingsManager::<T>::new() }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for BindingsManager<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BindingsManager::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for BindingsManager<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingsManager<T>) { BindingsManager::<T>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding<T> {
    pub base: T,
    pub manager: *mut BindingsManager<T>,
    pub name: basic_string<i8>,
    pub previous_binding: optional<*mut Binding<T>>,
    pub declaration_position: SourcePosition,
    pub used: bool,
    pub written: bool,
    pub unique_index: usize,
}

impl Binding<LocalLabel> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        manager: *mut BindingsManager<LocalLabel>,
        name: *const basic_string<i8>,
        args: *mut LocalLabel,
    ) {
        *(this as *mut LocalLabel) = LocalLabel::new_move(args);

        (*this).manager = manager;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);

        (*this).previous_binding = optional::<*mut Binding<LocalLabel>>::from_v(this);
        (*this).declaration_position = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        (*this).used = false;
        (*this).written = false;
        let v = *NEXT_UNIQUE_BINDING_INDEX.p();
        *NEXT_UNIQUE_BINDING_INDEX.p() = v.wrapping_add(1);
        (*this).unique_index = v;
        swap::<LocalLabel>(
            &raw mut (*this).previous_binding,
            UnorderedMapLocalLabel::index_string(&raw mut (*(*this).manager).current_bindings, name),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).used && !Self::skip_lint_check(this) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        lint_string_string_basic_string::<57>(
                            t_2.p(),
                            {
                                Self::binding_type_string(t.p(), this);
                                t.live()
                            },
                            rt::literal(b"'\0"),
                            &raw const (*this).name,
                            rt::literal(b"' is never used. Prefix with '_' if this is intentional.\0"),
                        );
                        t_2.live()
                    },
                    (*this).declaration_position,
                );
            }
        }
        if Self::check_written(this) && !(*this).written && !Self::skip_lint_check(this) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        lint_string_string_basic_string::<54>(
                            t_2.p(),
                            {
                                Self::binding_type_string(t.p(), this);
                                t.live()
                            },
                            rt::literal(b"'\0"),
                            &raw const (*this).name,
                            rt::literal(b"' is never assigned to. Use 'const' instead of 'let'.\0"),
                        );
                        t_2.live()
                    },
                    (*this).declaration_position,
                );
            }
        }
        optional::<*mut Binding<LocalLabel>>::assign_optional(
            UnorderedMapLocalLabel::index_string(&raw mut (*(*this).manager).current_bindings, &raw const (*this).name),
            &raw const (*this).previous_binding,
        );
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        LocalLabel::destroy(this as *mut LocalLabel);
    }

    #[inline]
    pub unsafe fn binding_type_string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_with_s(ret, c"Label ".as_ptr(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn check_written(this: *const Self) -> bool { false }
}

impl Binding<LocalValue> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        manager: *mut BindingsManager<LocalValue>,
        name: *const basic_string<i8>,
        args: *mut LocalValue,
    ) {
        LocalValue::construct_move(this as *mut LocalValue, args);

        (*this).manager = manager;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);

        (*this).previous_binding = optional::<*mut Binding<LocalValue>>::from_v(this);
        (*this).declaration_position = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get();
        (*this).used = false;
        (*this).written = false;
        let v = *NEXT_UNIQUE_BINDING_INDEX.p();
        *NEXT_UNIQUE_BINDING_INDEX.p() = v.wrapping_add(1);
        (*this).unique_index = v;
        swap::<LocalValue>(
            &raw mut (*this).previous_binding,
            UnorderedMapLocalValue::index_string(&raw mut (*(*this).manager).current_bindings, name),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).used && !Self::skip_lint_check(this) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        lint_string_string_basic_string::<57>(
                            t_2.p(),
                            {
                                Self::binding_type_string(t.p(), this);
                                t.live()
                            },
                            rt::literal(b"'\0"),
                            &raw const (*this).name,
                            rt::literal(b"' is never used. Prefix with '_' if this is intentional.\0"),
                        );
                        t_2.live()
                    },
                    (*this).declaration_position,
                );
            }
        }
        if rt::ok!(Self::check_written(this), rt::uncaught()) && !(*this).written && !Self::skip_lint_check(this) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                MessageBuilder::position(
                    {
                        lint_string_string_basic_string::<54>(
                            t_2.p(),
                            {
                                Self::binding_type_string(t.p(), this);
                                t.live()
                            },
                            rt::literal(b"'\0"),
                            &raw const (*this).name,
                            rt::literal(b"' is never assigned to. Use 'const' instead of 'let'.\0"),
                        );
                        t_2.live()
                    },
                    (*this).declaration_position,
                );
            }
        }
        optional::<*mut Binding<LocalValue>>::assign_optional(
            UnorderedMapLocalValue::index_string(&raw mut (*(*this).manager).current_bindings, &raw const (*this).name),
            &raw const (*this).previous_binding,
        );
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        LocalValue::destroy(this as *mut LocalValue);
    }

    #[inline]
    pub unsafe fn set_written(this: *mut Self) { (*this).written = true; }

    #[inline]
    pub unsafe fn binding_type_string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_with_s(ret, c"Variable ".as_ptr(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn check_written(this: *const Self) -> bool {
        // Do the check only for non-const variables and non struct types.
        let binding = *optional::<*mut Binding<LocalValue>>::deref_mut(UnorderedMapLocalValue::index_string(
            &raw mut (*(*this).manager).current_bindings,
            &raw const (*this).name,
        ));
        if !LocalValue::is_accessible_non_lazy(binding as *const LocalValue) {
            return false;
        }
        rt::local!(ref_, LocationReference);
        rt::ok!(LocalValue::get_location_reference(ref_, binding as *mut LocalValue, binding));
        let _ref = rt::guard(ref_);
        if !LocationReference::is_variable_access(ref_) {
            return false;
        }
        !Type::struct_supertype(VisitResult::type_(LocationReference::get_visit_result(ref_))).to_bool()
    }
}

impl<T: Copy> Binding<T> {
    #[inline]
    pub unsafe fn construct_identifier(
        this: *mut Self,
        manager: *mut BindingsManager<T>,
        name: *const Identifier,
        args: *mut T,
    ) where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(this, manager, &raw const (*name).value, args);
        (*this).declaration_position = (*name).base.pos;
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name }

    #[inline]
    pub unsafe fn declaration_position(this: *const Self) -> SourcePosition { (*this).declaration_position }

    #[inline]
    pub unsafe fn set_used(this: *mut Self) { (*this).used = true; }

    #[inline]
    pub unsafe fn unique_index(this: *const Self) -> usize { (*this).unique_index }

    #[inline]
    pub unsafe fn skip_lint_check(this: *const Self) -> bool {
        <basic_string<i8>>::length(&raw const (*this).name) > 0
            && *<basic_string<i8>>::index(&raw const (*this).name, 0) as u8 == b'_'
    }
}

impl rt::Destroy for Binding<LocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binding<LocalLabel>) {
        let _hidden = rt::hide_thrown();
        Binding::<LocalLabel>::destroy(this)
    }
}

impl rt::Destroy for Binding<LocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binding<LocalValue>) {
        let _hidden = rt::hide_thrown();
        Binding::<LocalValue>::destroy(this)
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, manager: *mut BindingsManager<T>, name: *const basic_string<i8>, args: *mut T);
}

impl Construct<LocalLabel> for Binding<LocalLabel> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        manager: *mut BindingsManager<LocalLabel>,
        name: *const basic_string<i8>,
        args: *mut LocalLabel,
    ) {
        Binding::<LocalLabel>::construct(this, manager, name, args)
    }
}

impl Construct<LocalValue> for Binding<LocalValue> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        manager: *mut BindingsManager<LocalValue>,
        name: *const basic_string<i8>,
        args: *mut LocalValue,
    ) {
        Binding::<LocalValue>::construct(this, manager, name, args)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Binding<LocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Binding::<LocalLabel>::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for Binding<LocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Binding::<LocalValue>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockBindings<T> {
    pub manager: *mut BindingsManager<T>,
    pub bindings: vector<
        unique_ptr<Binding<T>, default_delete<Binding<T>>>,
        allocator<unique_ptr<Binding<T>, default_delete<Binding<T>>>>,
    >,
}

impl<T: Copy> BlockBindings<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Binding<T>: Destroy<(), (), (), 0, 0, 0>,
    {
        vector::<
            unique_ptr<Binding<T>, default_delete<Binding<T>>>,
            allocator<unique_ptr<Binding<T>, default_delete<Binding<T>>>>,
        >::destroy_15(&raw mut (*this).bindings);
    }

    #[inline]
    pub unsafe fn new(manager: *mut BindingsManager<T>) -> Self {
        Self {
            manager,
            bindings: vector::<
                unique_ptr<Binding<T>, default_delete<Binding<T>>>,
                allocator<unique_ptr<Binding<T>, default_delete<Binding<T>>>>,
            >::new(),
        }
    }

    #[inline]
    pub unsafe fn add_identifier(
        this: *mut Self,
        name: *const Identifier,
        value: *mut T,
        mark_as_used: bool,
    ) -> *mut Binding<T>
    where
        __split_buffer<unique_ptr<Binding<T>, default_delete<Binding<T>>>>: rt::Destroy,
        unique_ptr<Binding<T>, default_delete<Binding<T>>>: rt::Destroy,
        Binding<T>: Construct<T>,
    {
        rt::ok!(Self::report_error_if_already_bound(this, &raw const (*name).value));
        rt::scoped!(
            unique_ptr<Binding<T>, default_delete<Binding<T>>>,
            binding = make_unique_with_args_bindings_manager_ptr_ref::<T>((*this).manager, name, value)
        );
        let result: *mut Binding<T> = binding.get();
        if mark_as_used {
            Binding::<T>::set_used(binding.arrow());
        }
        vector::<
            unique_ptr<Binding<T>, default_delete<Binding<T>>>,
            allocator<unique_ptr<Binding<T>, default_delete<Binding<T>>>>,
        >::push_back_move_move_9(&raw mut (*this).bindings, &raw mut binding);
        result
    }

    #[inline]
    pub unsafe fn report_error_if_already_bound(this: *mut Self, name: *const basic_string<i8>) {
        for binding in rt::each(
            vector::<
                unique_ptr<Binding<T>, default_delete<Binding<T>>>,
                allocator<unique_ptr<Binding<T>, default_delete<Binding<T>>>>,
            >::begin(&raw mut (*this).bindings)
            .__i,
            vector::<
                unique_ptr<Binding<T>, default_delete<Binding<T>>>,
                allocator<unique_ptr<Binding<T>, default_delete<Binding<T>>>>,
            >::end(&raw mut (*this).bindings)
            .__i,
        ) {
            if eq(Binding::<T>::name((*binding).arrow()), name) {
                {
                    report_error_4::<24, *const basic_string<i8>, 58, *mut SourcePosition, SourcePosition>(
                        rt::literal(b"redeclaration of name \"\0"),
                        name,
                        rt::literal(b"\" in the same block is illegal, previous declaration at: \0"),
                        &mut Binding::<T>::declaration_position((*binding).arrow()),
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
        this: *mut Self,
        name: *mut basic_string<i8>,
        value: *mut LocalValue,
        mark_as_used: bool,
    ) -> *mut Binding<LocalValue> {
        rt::ok!(Self::report_error_if_already_bound(this, name));
        rt::scoped!(UniquePtrLocalValue, binding = make_unique_local_value((*this).manager, name, value));
        let result: *mut Binding<LocalValue> = binding.get();
        if mark_as_used {
            Binding::<LocalValue>::set_used(binding.arrow());
        }
        VectorLocalValue::push_back_move_move_9(&raw mut (*this).bindings, &raw mut binding);
        result
    }
}

impl<T: Copy> rt::Destroy for BlockBindings<T>
where
    Binding<T>: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut BlockBindings<T>) {
        let _hidden = rt::hide_thrown();
        BlockBindings::<T>::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalValue {
    pub value: optional_2<LocationReference, OptionalMoveBaseLocationReference>,
    pub lazy: OptionalFn_19,
    pub inaccessible_explanation: basic_string<i8>,
}

impl LocalValue {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_copy_location_reference(
            &raw mut (*this).value,
            &raw const (*p1).value,
        );

        OptionalFn_19::construct_copy_fn(&raw mut (*this).lazy, &raw const (*p1).lazy);

        <basic_string<i8>>::construct_copy(
            &raw mut (*this).inaccessible_explanation,
            &raw const (*p1).inaccessible_explanation,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_move_location_reference(
            &raw mut (*this).value,
            &raw mut (*p1).value,
        );
        OptionalFn_19::construct_move_optional_move_3(&raw mut (*this).lazy, &raw mut (*p1).lazy);
        <basic_string<i8>>::construct_move(
            &raw mut (*this).inaccessible_explanation,
            &raw mut (*p1).inaccessible_explanation,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).inaccessible_explanation);
        OptionalFn_19::destroy(&raw mut (*this).lazy);
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::destroy(&raw mut (*this).value);
    }
}

impl json_parser::ConstructCopy<*mut LocalValue, 0, (), (), (), (), (), (), (), (), (), (), 0> for LocalValue {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { LocalValue::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LocalValue::destroy(this) }
}

impl LocalValue {
    #[inline]
    pub unsafe fn construct(this: *mut Self, reference: *mut LocationReference) {
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_from_v(
            &raw mut (*this).value,
            reference,
        );

        (*this).lazy = OptionalFn_19::new();

        <basic_string<i8>>::construct(&raw mut (*this).inaccessible_explanation);
    }

    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, inaccessible_explanation: *mut basic_string<i8>) {
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct(&raw mut (*this).value);

        (*this).lazy = OptionalFn_19::new();

        <basic_string<i8>>::construct_move(&raw mut (*this).inaccessible_explanation, inaccessible_explanation);
    }

    #[inline]
    pub unsafe fn construct_from_fn(this: *mut Self, lazy: *mut function<*mut LocationReference>) {
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct(&raw mut (*this).value);

        (*this).lazy = OptionalFn_19::from_v(lazy);

        <basic_string<i8>>::construct(&raw mut (*this).inaccessible_explanation);
    }

    #[inline]
    pub unsafe fn get_location_reference(ret: *mut LocationReference, this: *mut Self, binding: *mut Binding<Self>) {
        if optional_2::<LocationReference, OptionalMoveBaseLocationReference>::to_bool_2(&raw const (*this).value) {
            let ref_ =
                optional_2::<LocationReference, OptionalMoveBaseLocationReference>::deref_mut_2(&raw mut (*this).value)
                    as *const LocationReference;
            if LocationReference::is_variable_access(ref_) {
                // Attach the binding to enable the never-assigned-to lint check.
                {
                    rt::temp!(t, VisitResult);
                    LocationReference::variable_access(
                        ret,
                        {
                            VisitResult::construct_copy(t.p(), LocationReference::get_visit_result(ref_));
                            t.live()
                        },
                        optional::<*mut Binding<Self>>::from_v_ref(binding),
                    );
                }
                return;
            }
            LocationReference::construct_copy(ret, ref_);
        } else if OptionalFn_19::to_bool(&raw const (*this).lazy) {
            rt::ok!(<function<*mut LocationReference>>::call_fn(ret, OptionalFn_19::deref_mut(&raw mut (*this).lazy)));
            return;
        } else {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw({
                        error_4::<
                            *const [i8; 15],
                            *const basic_string<i8>,
                            *const [i8; 3],
                            *mut basic_string<i8>,
                            *mut basic_string<i8>,
                        >(
                            t.p(),
                            rt::literal(b"Cannot access \0"),
                            Binding::<Self>::name(binding),
                            rt::literal(b": \0"),
                            &raw mut (*this).inaccessible_explanation,
                        );
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    #[inline]
    pub unsafe fn is_accessible_non_lazy(this: *const Self) -> bool {
        OptionalStorageBaseLocationReference::has_value_2(&raw const (*this).value.base.base.base.base.base)
    }
}

impl rt::Destroy for LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalValue) { LocalValue::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalLabel {
    pub block: *mut Block,
    pub parameter_types: VectorTypePtrAllocator,
}

impl LocalLabel {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { block: (*p1).block, parameter_types: VectorTypePtrAllocator::new_move(&raw mut (*p1).parameter_types) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypePtrAllocator::destroy_3(&raw mut (*this).parameter_types); }

    #[inline]
    pub unsafe fn new(block: *mut Block, parameter_types: *mut VectorTypePtrAllocator) -> Self {
        Self { block, parameter_types: VectorTypePtrAllocator::new_move(parameter_types) }
    }
}

impl rt::Destroy for LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalLabel) { LocalLabel::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arguments {
    pub parameters: VisitResultVector,
    pub labels: VectorLocalLabelBindingPtrAllocator,
}

impl Arguments {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { parameters: VisitResultVector::new(), labels: VectorLocalLabelBindingPtrAllocator::new() }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            parameters: VisitResultVector::new_move(&raw mut (*p1).parameters),
            labels: VectorLocalLabelBindingPtrAllocator::new_move(&raw mut (*p1).labels),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VisitResultVector::construct_copy(&raw mut (*this).parameters, &raw const (*p1).parameters);

        VectorLocalLabelBindingPtrAllocator::construct_copy_2(&raw mut (*this).labels, &raw const (*p1).labels);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorLocalLabelBindingPtrAllocator::destroy_3(&raw mut (*this).labels);
        VisitResultVector::destroy(&raw mut (*this).parameters);
    }
}

impl rt::Destroy for Arguments {
    #[inline(always)]
    unsafe fn destroy(this: *mut Arguments) { Arguments::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitor {
    pub assembler: optional_2<CfgAssembler, OptionalMoveBaseCfgAssembler>,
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
    pub debug_macros_cc: basic_stringstream,
    pub debug_macros_h: basic_stringstream,
    pub output_type: OutputType,
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::construct(&raw mut (*this).assembler);

        NullOStream::construct(&raw mut (*this).null_stream);

        (*this).bitfield_expressions = UnorderedMapIdentifier::new();

        (*this).inlining_macros = UnorderedSetMacro::new();

        basic_stringstream::construct(&raw mut (*this).debug_macros_cc);

        basic_stringstream::construct(&raw mut (*this).debug_macros_h);
        (*this).output_type = OutputType::CSA;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        basic_stringstream::destroy(&raw mut (*this).debug_macros_h);
        basic_stringstream::destroy(&raw mut (*this).debug_macros_cc);
        UnorderedSetMacro::destroy_2(&raw mut (*this).inlining_macros);
        UnorderedMapIdentifier::destroy_3(&raw mut (*this).bitfield_expressions);
        NullOStream::destroy(&raw mut (*this).null_stream);
        optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::destroy(&raw mut (*this).assembler);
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
    pub value_bindings_manager: ContextualVariableScopeValueBindingsManager,
    pub label_bindings_manager: ContextualVariableScopeLabelBindingsManager,
}

impl rt::Destroy for BindingsManagersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingsManagersScope) { BindingsManagersScope::destroy(this) }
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
    pub visitor: *mut ImplementationVisitor,
    pub base: BottomOffset,
    pub closed: bool,
}

impl ImplementationVisitorStackScope {
    #[inline]
    pub unsafe fn new(visitor: *mut ImplementationVisitor) -> Self {
        let mut this = Self { visitor, base: rt::room!(BottomOffset), closed: false };
        this.base = Stack::<*const Type>::above_top(CfgAssembler::current_stack(ImplementationVisitor::assembler(
            this.visitor,
        )));
        this
    }

    #[inline]
    pub unsafe fn yield_(ret: *mut VisitResult, this: *mut Self, result: *mut VisitResult) {
        (*this).closed = true;
        if !VisitResult::is_on_stack(result) {
            if !rt::ok!(CfgAssembler::current_block_is_complete(ImplementationVisitor::assembler((*this).visitor))) {
                rt::ok!(CfgAssembler::drop_to(ImplementationVisitor::assembler((*this).visitor), (*this).base));
            }
            VisitResult::construct_move(ret, result);
            return;
        }
        rt::ok!(CfgAssembler::drop_to(
            ImplementationVisitor::assembler((*this).visitor),
            (*VisitResult::stack_range(result)).end()
        ));
        rt::ok!(CfgAssembler::delete_range(
            ImplementationVisitor::assembler((*this).visitor),
            StackRange::new((*this).base, (*VisitResult::stack_range(result)).begin())
        ));
        (*this).base = Stack::<*const Type>::above_top(CfgAssembler::current_stack(ImplementationVisitor::assembler(
            (*this).visitor,
        )));
        VisitResult::construct_with_stack_range(
            ret,
            VisitResult::type_(result),
            CfgAssembler::top_range(
                ImplementationVisitor::assembler((*this).visitor),
                (*VisitResult::stack_range(result)).size(),
            ),
        );
    }

    #[inline]
    pub unsafe fn close(this: *mut Self) {
        (*this).closed = true;
        if !rt::ok!(CfgAssembler::current_block_is_complete(ImplementationVisitor::assembler((*this).visitor))) {
            rt::ok!(CfgAssembler::drop_to(ImplementationVisitor::assembler((*this).visitor), (*this).base));
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).closed {
            rt::ok!(Self::close(this), rt::uncaught());
        }
    }
}

impl rt::Destroy for ImplementationVisitorStackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitorStackScope) {
        let _hidden = rt::hide_thrown();
        ImplementationVisitorStackScope::destroy(this)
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
    pub unsafe fn construct(this: *mut Self, break_block: *mut Block, continue_block: *mut Block) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorTypePtrAllocator);
            rt::temp!(t_3, LocalLabel);
            Binding::<LocalLabel>::construct(
                &raw mut (*this).break_binding,
                ContextualVariableLabelBindingsManager::get(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), *BREAK_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    *t_3.p() = LocalLabel::new(break_block, {
                        *t_2.p() = VectorTypePtrAllocator::new();
                        t_2.live()
                    });
                    t_3.live()
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorTypePtrAllocator);
            rt::temp!(t_3, LocalLabel);
            Binding::<LocalLabel>::construct(
                &raw mut (*this).continue_binding,
                ContextualVariableLabelBindingsManager::get(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), *CONTINUE_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    *t_3.p() = LocalLabel::new(continue_block, {
                        *t_2.p() = VectorTypePtrAllocator::new();
                        t_2.live()
                    });
                    t_3.live()
                },
            );
        }
    }
}

impl rt::Destroy for BreakContinueActivator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakContinueActivator) {
        let _hidden = rt::hide_thrown();
        BreakContinueActivator::destroy(this)
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn check_initializers_wellformed(
        this: *mut Self,
        aggregate_name: *const basic_string<i8>,
        aggregate_fields: *const VectorField,
        initializers: *const VectorNameAndExpression,
        ignore_first_field: bool,
    ) {
        let fields_offset = if ignore_first_field { 1i32 } else { 0i32 } as usize;
        let mut fields_size: usize = VectorField::size(aggregate_fields).wrapping_sub(fields_offset);
        let mut i: usize = 0;
        while i < fields_size.min(VectorNameAndExpression::size(initializers)) {
            let field_name =
                &raw const (*VectorField::index_const(aggregate_fields, i + fields_offset)).name_and_type.name;
            let found_name = (*VectorNameAndExpression::index_const(initializers, i)).name;
            if !eq(field_name, &raw const (*found_name).value) {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        MessageBuilder::throw(MessageBuilder::position(
                            {
                                error_i8_3::<
                                    22,
                                    *const basic_string<i8>,
                                    15,
                                    *mut basic_string<i8>,
                                    2,
                                    *const basic_string<i8>,
                                    *mut basic_string<i8>,
                                >(
                                    t.p(),
                                    rt::literal(b"Expected field name \"\0"),
                                    field_name,
                                    rt::literal(b"\" instead of \"\0"),
                                    &raw mut (*found_name).value,
                                    rt::literal(b"\"\0"),
                                );
                                t.live()
                            },
                            (*found_name).base.pos,
                        ));
                        return rt::nothing();
                    }
                }
            }
            i += 1;
        }
        if fields_size != VectorNameAndExpression::size(initializers) {
            {
                report_error_3::<
                    *const [i8; 10],
                    *mut usize,
                    [i8; 19],
                    basic_string<i8>,
                    *const [i8; 8],
                    *mut usize,
                    usize,
                >(
                    rt::literal(b"expected \0"),
                    &raw mut fields_size,
                    rt::literal(b" initializers for \0"),
                    aggregate_name,
                    rt::literal(b" found \0"),
                    &mut VectorNameAndExpression::size(initializers),
                );
                return rt::nothing();
            };
        }
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, stmt: *mut TypeswitchStatement) -> *const Type {
        // This should have been desugared before.
        unreachable!()
    }
}

impl BindingsManagersScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ContextualVariableScopeValueBindingsManager::construct_4(&raw mut (*this).value_bindings_manager);

        ContextualVariableScopeLabelBindingsManager::construct_4(&raw mut (*this).label_bindings_manager);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContextualVariableScopeLabelBindingsManager::destroy(&raw mut (*this).label_bindings_manager);
        ContextualVariableScopeValueBindingsManager::destroy(&raw mut (*this).value_bindings_manager);
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn set_dry_run(this: *mut Self, is_dry_run: bool) { (*this).is_dry_run = is_dry_run; }
}

impl BreakContinueActivator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Binding::<LocalLabel>::destroy(&raw mut (*this).continue_binding);
        Binding::<LocalLabel>::destroy(&raw mut (*this).break_binding);
    }
}

impl ImplementationVisitor {
    #[inline]
    pub unsafe fn generate_call(
        ret: *mut VisitResult,
        this: *mut Self,
        callable_name: *mut basic_string<i8>,
        parameters: *mut Arguments,
        specialization_types: *const VectorTypePtrAllocator,
        tail_call: bool,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, QualifiedName);
            rt::temp!(t_3, Arguments);
            rt::ok!(Self::generate_call_qualified_name(
                ret,
                this,
                {
                    QualifiedName::construct(t_2.p(), {
                        <basic_string<i8>>::construct_move(t.p(), callable_name);
                        t.live()
                    });
                    t_2.live()
                },
                {
                    *t_3.p() = Arguments::new_move(parameters);
                    t_3.live()
                },
                specialization_types,
                tail_call
            ));
        }
    }

    #[inline]
    pub unsafe fn csa_ccfile(this: *mut Self) -> *mut basic_ostream {
        let streams = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
        if !streams.is_null() {
            match (*this).output_type {
                OutputType::CSA => {
                    return (&raw mut (*streams).csa_ccfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream;
                }
                OutputType::CCDebug => {
                    return (&raw mut (*this).debug_macros_cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream;
                }
            }
        }
        &raw mut (*this).null_stream as *mut basic_ostream
    }

    #[inline]
    pub unsafe fn csa_headerfile(this: *mut Self) -> *mut basic_ostream {
        let streams = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
        if !streams.is_null() {
            match (*this).output_type {
                OutputType::CSA => {
                    return (&raw mut (*streams).csa_headerfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream;
                }
                OutputType::CCDebug => {
                    return (&raw mut (*this).debug_macros_h as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream;
                }
            }
        }
        &raw mut (*this).null_stream as *mut basic_ostream
    }

    #[inline]
    pub unsafe fn rust_file(this: *mut Self) -> *mut basic_ostream {
        let streams = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
        if !streams.is_null() {
            return (&raw mut (*streams).rust_file as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                as *mut basic_ostream;
        }
        &raw mut (*this).null_stream as *mut basic_ostream
    }

    #[inline]
    pub unsafe fn assembler(this: *mut Self) -> *mut CfgAssembler {
        optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::deref_mut_2(&raw mut (*this).assembler)
    }

    #[inline]
    pub unsafe fn set_return_value(this: *mut Self, return_value: *mut VisitResult) {
        let current_return_value: *mut optional_2<VisitResult, OptionalMoveBaseVisitResult> =
            ContextualVariableCurrentReturnValue::get();
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(current_return_value, return_value);
    }

    #[inline]
    pub unsafe fn get_and_clear_return_value(ret: *mut VisitResult, this: *mut Self) {
        VisitResult::construct_copy(
            ret,
            optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_mut_2(
                ContextualVariableCurrentReturnValue::get(),
            ),
        );
        let _return_value = rt::guard(ret);
        optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_2(
            ContextualVariableCurrentReturnValue::get(),
            NULLOPT,
        );
        core::mem::forget(_return_value);
    }

    #[inline]
    pub unsafe fn write_file(this: *mut Self, file: *const basic_string<i8>, content: *const basic_string<i8>) {
        if (*this).is_dry_run {
            return;
        }
        replace_file_contents_if_different(file, content);
    }

    #[inline]
    pub unsafe fn try_get_source_for_bitfield_expression(
        this: *const Self,
        expr: *const Expression,
    ) -> *const Identifier {
        let it: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeIdentifier>> =
            UnorderedMapIdentifier::find_const_expression(&raw const (*this).bitfield_expressions, &raw const expr);
        if eq_hash_const_iterator::<*const Expression, *const Identifier>(
            it,
            UnorderedMapIdentifier::end_const(&raw const (*this).bitfield_expressions),
        ) {
            return std::ptr::null::<Identifier>();
        }
        (*it.arrow()).second
    }

    #[inline]
    pub unsafe fn propagate_bitfield_mark(this: *mut Self, original: *const Expression, derived: *const Expression) {
        let source: *const Identifier = Self::try_get_source_for_bitfield_expression(this, original);
        if !source.is_null() {
            *UnorderedMapIdentifier::index_ptr(&raw mut (*this).bitfield_expressions, &raw const derived) = source;
        }
    }
}

impl rt::Destroy for ImplementationVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitor) { ImplementationVisitor::destroy(this) }
}

pub static NEXT_UNIQUE_BINDING_INDEX: rt::Global<usize> = rt::Global::new(0);

pub static BUILTIN_INCLUDES_MARKER: rt::Global<*const i8> =
    rt::Global::new(c"// __BUILTIN_INCLUDES_MARKER__\n".as_ptr());

pub unsafe fn base64_encode(ret: *mut basic_string<i8>, input: basic_string_view<i8, CharTraitsI8>) {
    <basic_string<i8>>::construct_with_n(
        ret,
        base64_length_from_binary(input.size(), BASE64_DEFAULT),
        0,
        rt::zeroed!(allocator<i8>),
    );
    let _output = rt::guard(ret);
    let written: usize =
        binary_to_base64(input.data(), input.size(), <basic_string<i8>>::data_mut(ret), BASE64_DEFAULT);
    core::mem::forget(_output);
}

/// Returns the path of `file` as recorded in the Torque CLI invocation (with any
/// relative `../` or `./` prefixes stripped), preserving the repository root
/// prefix passed via `-v8-root` (e.g. `third_party/v8/HEAD/...`) so that
/// generated Kythe VNames match the paths indexed by Kythe extractors.
pub unsafe fn kythe_source_file_path(ret: *mut basic_string<i8>, file: SourceId) {
    rt::local!(abs_path, basic_string<i8>);
    SourceFileMap::absolute_path(abs_path, file);
    let _abs_path = rt::guard(abs_path);
    let mut path: basic_string_view<i8, CharTraitsI8> = <basic_string<i8>>::to_string_view(abs_path);
    loop {
        if path.starts_with_str(c"../".as_ptr()) {
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut path, 3);
        } else if path.starts_with_str(c"./".as_ptr()) {
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut path, 2);
        } else if path.starts_with_str(c"/".as_ptr()) {
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut path, 1);
        } else {
            break;
        }
    }
    <basic_string<i8>>::construct_with_t(ret, path, rt::zeroed!(allocator<i8>));
}

pub unsafe fn emit_kythe_inline_metadata(stream: *mut basic_ostream, rules: *const VectorKytheInlineMetadata) {
    if !GlobalContext::has_kythe_inline_metadata() || VectorKytheInlineMetadata::empty(rules) {
        return;
    }
    let corpus: *const basic_string<i8> = GlobalContext::kythe_default_corpus();
    rt::local!(json, basic_stringstream);
    basic_stringstream::construct(json);
    let _json = rt::guard(json);
    print_str(
        print_str(
            print_str(
                (json as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"{\n".as_ptr(),
            ),
            c"  \"type\": \"kythe0\",\n".as_ptr(),
        ),
        c"  \"meta\": [\n".as_ptr(),
    );
    {
        let mut i: usize = 0;
        while i < VectorKytheInlineMetadata::size(rules) {
            let rule_path = &raw const (*VectorKytheInlineMetadata::index_const(rules, i)).vname_path;
            if i > 0 {
                print_str(
                    (json as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c",\n".as_ptr(),
                );
            }
            if (*VectorKytheInlineMetadata::index_const(rules, i)).is_call_anchor {
                print_str(print_str(print_str(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str((json as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"    {\n".as_ptr()), c"      \"type\": \"anchor_anchor\",\n".as_ptr()), c"      \"target_begin\": ".as_ptr()), (*VectorKytheInlineMetadata::index_const(rules, i)).begin), c",\n".as_ptr()), c"      \"target_end\": ".as_ptr()), (*VectorKytheInlineMetadata::index_const(rules, i)).end), c",\n".as_ptr()), c"      \"source_begin\": ".as_ptr()), (*VectorKytheInlineMetadata::index_const(rules, i)).source_begin), c",\n".as_ptr()), c"      \"source_end\": ".as_ptr()), (*VectorKytheInlineMetadata::index_const(rules, i)).source_end), c",\n".as_ptr()), c"      \"edge\": \"/kythe/edge/ref/call\",\n".as_ptr()), c"      \"source_vname\": {\n".as_ptr()), c"        \"signature\": \"\",\n".as_ptr()), c"        \"corpus\": \"".as_ptr()), corpus), c"\",\n".as_ptr()), c"        \"path\": \"".as_ptr()), rule_path), c"\",\n".as_ptr()), c"        \"language\": \"torque\",\n".as_ptr()), c"        \"root\": \"\"\n".as_ptr()), c"      }\n".as_ptr()), c"    }".as_ptr());
            } else {
                print_str(print_str(print_str(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_str(print_string(print_str(print_str(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(basic_ostream::shl_usize(print_str(print_str(print_str((json as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"    {\n".as_ptr()), c"      \"type\": \"anchor_defines\",\n".as_ptr()), c"      \"begin\": ".as_ptr()), (*VectorKytheInlineMetadata::index_const(rules, i)).begin), c",\n".as_ptr()), c"      \"end\": ".as_ptr()), (*VectorKytheInlineMetadata::index_const(rules, i)).end), c",\n".as_ptr()), c"      \"edge\": \"%/kythe/edge/generates\",\n".as_ptr()), c"      \"vname\": {\n".as_ptr()), c"        \"signature\": \"".as_ptr()), &raw const (*VectorKytheInlineMetadata::index_const(rules, i)).vname_sig), c"\",\n".as_ptr()), c"        \"corpus\": \"".as_ptr()), corpus), c"\",\n".as_ptr()), c"        \"path\": \"".as_ptr()), rule_path), c"\",\n".as_ptr()), c"        \"language\": \"torque\",\n".as_ptr()), c"        \"root\": \"\"\n".as_ptr()), c"      }\n".as_ptr()), c"    }".as_ptr());
            }
            i += 1;
        }
    }
    print_str(
        (json as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        c"\n  ]\n}\n".as_ptr(),
    );
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        print_str(
            print_string(
                print_str(
                    print_str(
                        print_str(
                            print_str(stream, c"\n#ifdef KYTHE_IS_RUNNING\n".as_ptr()),
                            c"#pragma kythe_inline_metadata \"v8_torque_metadata\"\n".as_ptr(),
                        ),
                        c"#endif\n".as_ptr(),
                    ),
                    c"// v8_torque_metadata ".as_ptr(),
                ),
                {
                    base64_encode(
                        t_2.p(),
                        <basic_string<i8>>::to_string_view({
                            basic_stringstream::str(t.p(), json);
                            t.live()
                        }),
                    );
                    t_2.live()
                },
            ),
            c"\n".as_ptr(),
        );
    }
}

impl ImplementationVisitor {
    pub unsafe fn visit_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut Expression) {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(scope, &raw mut (*expr).base.pos);
        let _scope = rt::guard(scope);
        match (*expr).base.kind {
            AstNodeKind::CallExpression => {
                rt::ok!(Self::visit_call_expression(ret, this, CallExpression::cast(expr as *mut AstNode), false));
            }
            AstNodeKind::CallMethodExpression => {
                rt::ok!(Self::visit_call_method_expression(
                    ret,
                    this,
                    CallMethodExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::IntrinsicCallExpression => {
                rt::ok!(Self::visit_intrinsic_call_expression(
                    ret,
                    this,
                    IntrinsicCallExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::StructExpression => {
                rt::ok!(Self::visit_struct_expression(ret, this, StructExpression::cast(expr as *mut AstNode)));
            }
            AstNodeKind::LogicalOrExpression => {
                rt::ok!(Self::visit_logical_or_expression(ret, this, LogicalOrExpression::cast(expr as *mut AstNode)));
            }
            AstNodeKind::LogicalAndExpression => {
                rt::ok!(Self::visit_logical_and_expression(
                    ret,
                    this,
                    LogicalAndExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::SpreadExpression => {
                rt::ok!(Self::visit_spread_expression(ret, this, SpreadExpression::cast(expr as *mut AstNode)));
            }
            AstNodeKind::ConditionalExpression => {
                rt::ok!(Self::visit_conditional_expression(
                    ret,
                    this,
                    ConditionalExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::IdentifierExpression => {
                rt::ok!(Self::visit_location_expression(
                    ret,
                    this,
                    IdentifierExpression::cast(expr as *mut AstNode) as *mut LocationExpression
                ));
            }
            AstNodeKind::StringLiteralExpression => {
                rt::ok!(Self::visit_string_literal_expression(
                    ret,
                    this,
                    StringLiteralExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::IntegerLiteralExpression => {
                rt::ok!(Self::visit_integer_literal_expression(
                    ret,
                    this,
                    IntegerLiteralExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::FloatingPointLiteralExpression => {
                rt::ok!(Self::visit_floating_point_literal_expression(
                    ret,
                    this,
                    FloatingPointLiteralExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::FieldAccessExpression => {
                rt::ok!(Self::visit_field_access_expression(
                    ret,
                    this,
                    FieldAccessExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::ElementAccessExpression => {
                rt::ok!(Self::visit_location_expression(
                    ret,
                    this,
                    ElementAccessExpression::cast(expr as *mut AstNode) as *mut LocationExpression
                ));
            }
            AstNodeKind::DereferenceExpression => {
                rt::ok!(Self::visit_location_expression(
                    ret,
                    this,
                    DereferenceExpression::cast(expr as *mut AstNode) as *mut LocationExpression
                ));
            }
            AstNodeKind::AssignmentExpression => {
                rt::ok!(Self::visit_assignment_expression(ret, this, AssignmentExpression::cast(expr as *mut AstNode)));
            }
            AstNodeKind::IncrementDecrementExpression => {
                rt::ok!(Self::visit_increment_decrement_expression(
                    ret,
                    this,
                    IncrementDecrementExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::NewExpression => {
                rt::ok!(Self::visit_new_expression(ret, this, NewExpression::cast(expr as *mut AstNode)));
            }
            AstNodeKind::AssumeTypeImpossibleExpression => {
                rt::ok!(Self::visit_assume_type_impossible_expression(
                    ret,
                    this,
                    AssumeTypeImpossibleExpression::cast(expr as *mut AstNode)
                ));
            }
            AstNodeKind::StatementExpression => {
                rt::ok!(Self::visit_statement_expression(ret, this, StatementExpression::cast(expr as *mut AstNode)));
            }
            AstNodeKind::TryLabelExpression => {
                rt::ok!(Self::visit_try_label_expression(ret, this, TryLabelExpression::cast(expr as *mut AstNode)));
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_statement(this: *mut Self, stmt: *mut Statement) -> *const Type {
        rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(scope, &raw mut (*stmt).base.pos);
        let _scope = rt::guard(scope);
        let _stack_scope = rt::scoped(ImplementationVisitorStackScope::new(this));
        let result: *const Type = match (*stmt).base.kind {
            AstNodeKind::BlockStatement => {
                rt::ok!(Self::visit_block_statement(this, BlockStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::ExpressionStatement => {
                rt::ok!(Self::visit_expression_statement(this, ExpressionStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::IfStatement => {
                rt::ok!(Self::visit_if_statement(this, IfStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::WhileStatement => {
                rt::ok!(Self::visit_while_statement(this, WhileStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::TypeswitchStatement => Self::visit(this, TypeswitchStatement::cast(stmt as *mut AstNode)),
            AstNodeKind::ForLoopStatement => {
                rt::ok!(Self::visit_for_loop_statement(this, ForLoopStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::BreakStatement => {
                rt::ok!(Self::visit_break_statement(this, BreakStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::ContinueStatement => {
                rt::ok!(Self::visit_continue_statement(this, ContinueStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::ReturnStatement => {
                rt::ok!(Self::visit_return_statement(this, ReturnStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::DebugStatement => {
                rt::ok!(Self::visit_debug_statement(this, DebugStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::AssertStatement => {
                rt::ok!(Self::visit_assert_statement(this, AssertStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::TailCallStatement => {
                rt::ok!(Self::visit_tail_call_statement(this, TailCallStatement::cast(stmt as *mut AstNode)))
            }
            AstNodeKind::VarDeclarationStatement => rt::ok!(Self::visit_var_declaration_statement(
                this,
                VarDeclarationStatement::cast(stmt as *mut AstNode)
            )),
            AstNodeKind::GotoStatement => {
                rt::ok!(Self::visit_goto_statement(this, GotoStatement::cast(stmt as *mut AstNode)))
            }
            _ => unreachable!(),
        };
        result
    }

    pub unsafe fn begin_generated_files(this: *mut Self) {
        rt::local!(contains_class_asserts, SetSourceId);
        SetSourceId::construct(contains_class_asserts);
        let _contains_class_asserts = rt::guard(contains_class_asserts);
        {
            rt::local!(range, VectorClassType);
            TypeOracle::get_classes(range);
            let _range = rt::guard(range);
            for type_ in rt::values(VectorClassType::begin(range).__i, VectorClassType::end(range).__i) {
                if ClassType::should_generate_cpp_object_layout_definition_asserts(type_) {
                    SetSourceId::insert_move_source_id(
                        contains_class_asserts,
                        &mut ClassType::attributed_to_file(type_),
                    );
                }
            }
        }
        {
            rt::local!(range, VectorSourceId);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for source in rt::values(VectorSourceId::begin(range).__i, VectorSourceId::end(range).__i) {
                let streams: *mut PerFileStreams = GlobalContext::generated_per_file(source);
                // Output beginning of CSA .cc file.
                let file = &raw mut (*streams).csa_cc;
                let range_2: *const SetCppInclude = GlobalContext::cpp_includes();
                let mut begin: TreeConstIteratorCppInclude = SetCppInclude::begin_const(range_2);
                let end: TreeConstIteratorCppInclude = SetCppInclude::end_const(range_2);
                while ne_tree_const_iterator::<CppInclude, __tree_node<CppInclude, CppInclude>>(begin, end) {
                    let include: *const CppInclude = TreeConstIteratorCppInclude::deref::<CppInclude>(&raw const begin);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            File::shl::<2>(
                                File::shl_string(File::shl::<10>(file, rt::literal(b"#include \0")), {
                                    string_literal_quote(t.p(), &raw const (*include).include_path);
                                    t.live()
                                }),
                                rt::literal(b"\n\0"),
                            );
                        }
                    }
                    TreeConstIteratorCppInclude::inc(&raw mut begin);
                }
                File::shl::<50>(file, rt::literal(b"#include \"src/codegen/code-stub-assembler-inl.h\"\n\0"));
                File::shl::<23>(file, rt::literal(b"// Required Builtins:\n\0"));
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    File::shl_string(file, {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str_move(t_3.p(), c"#include \"torque-generated/".as_ptr(), {
                                    rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t.p(), source));
                                    t.live()
                                });
                                t_3.live()
                            },
                            c"-tq-csa.h\"\n".as_ptr(),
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
                File::shl_str(file, *BUILTIN_INCLUDES_MARKER.p());
                File::shl::<2>(file, rt::literal(b"\n\0"));
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    File::begin_namespace_with_name1(
                        &raw mut (*streams).csa_cc,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                c"internal".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                }
                print_str(
                    (&raw mut (*streams).csa_ccfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    c"\n".as_ptr(),
                );
                // Output beginning of CSA .h file.
                {
                    let file = &raw mut (*streams).csa_header;
                    let mut header_define = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        add_move_str(
                            &raw mut header_define,
                            {
                                add_str_move(t_3.p(), c"V8_GEN_TORQUE_GENERATED_".as_ptr(), {
                                    underlinify_path(t_2.p(), {
                                        <basic_string<i8>>::construct_copy(
                                            t.p(),
                                            SourceFileMap::path_from_v8_root(source),
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                t_3.live()
                            },
                            c"_CSA_H_".as_ptr(),
                        );
                    }
                    let _header_define = rt::guard(&raw mut header_define);
                    File::begin_include_guard(&raw mut (*streams).csa_header, &raw const header_define);
                    File::shl::<54>(file, rt::literal(b"#include \"src/builtins/torque-csa-header-includes.h\"\n\0"));
                    File::shl::<2>(file, rt::literal(b"\n\0"));
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        File::begin_namespace_with_name1(
                            &raw mut (*streams).csa_header,
                            {
                                <basic_string<i8>>::construct_with_s(t.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_2.p(),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            },
                        );
                    }
                    print_str(
                        (&raw mut (*streams).csa_headerfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                            as *mut basic_ostream,
                        c"\n".as_ptr(),
                    );
                }
                // Output beginning of class definition .cc file.
                let file = &raw mut (*streams).class_definition_cc;
                if SetSourceId::count_source_id(contains_class_asserts, &raw const source) != 0 {
                    {
                        rt::temp!(t, basic_string<i8>);
                        File::shl::<6>(
                            File::shl_string(File::shl::<11>(file, rt::literal(b"#include \"\0")), {
                                rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t.p(), source));
                                t.live()
                            }),
                            rt::literal(b".h\"\n\n\0"),
                        );
                    }
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    File::begin_namespace_with_name1(
                        &raw mut (*streams).class_definition_cc,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                c"internal".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                }
                print_str(
                    (&raw mut (*streams).class_definition_ccfile as *mut u8)
                        .add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\n".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn end_generated_files(this: *mut Self) {
        {
            rt::local!(range, VectorSourceId);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for file in rt::values(VectorSourceId::begin(range).__i, VectorSourceId::end(range).__i) {
                let streams: *mut PerFileStreams = GlobalContext::generated_per_file(file);
                // Output ending of CSA .cc file.
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    File::end_namespace_with_name1(
                        &raw mut (*streams).csa_cc,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                c"internal".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                }
                // Output ending of CSA .h file.
                {
                    let mut header_define = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        add_move_str(
                            &raw mut header_define,
                            {
                                add_str_move(t_3.p(), c"V8_GEN_TORQUE_GENERATED_".as_ptr(), {
                                    underlinify_path(t_2.p(), {
                                        <basic_string<i8>>::construct_copy(
                                            t.p(),
                                            SourceFileMap::path_from_v8_root(file),
                                        );
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                t_3.live()
                            },
                            c"_CSA_H_".as_ptr(),
                        );
                    }
                    let _header_define = rt::guard(&raw mut header_define);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        File::end_namespace_with_name1(
                            &raw mut (*streams).csa_header,
                            {
                                <basic_string<i8>>::construct_with_s(t.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_2.p(),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            },
                        );
                    }
                    print_str(
                        (&raw mut (*streams).csa_headerfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                            as *mut basic_ostream,
                        c"\n".as_ptr(),
                    );
                    emit_kythe_inline_metadata(
                        (&raw mut (*streams).csa_headerfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                            as *mut basic_ostream,
                        &raw const (*streams).csa_header_rules,
                    );
                    File::end_include_guard(&raw mut (*streams).csa_header, &raw const header_define);
                }
                // Output ending of class definition .cc file.
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    File::end_namespace_with_name1(
                        &raw mut (*streams).class_definition_cc,
                        {
                            <basic_string<i8>>::construct_with_s(t.p(), c"v8".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                c"internal".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                }
            }
        }
    }

    pub unsafe fn begin_debug_macros_file(this: *mut Self) {
        // TODO(torque-builer): Can use builder for debug_macros*_
        let source = (&raw mut (*this).debug_macros_cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
            as *mut basic_ostream;
        let header = (&raw mut (*this).debug_macros_h as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
            as *mut basic_ostream;
        print_str(source, c"#include \"torque-generated/debug-macros.h\"\n\n".as_ptr());
        print_str(source, c"\n".as_ptr());
        print_str(source, c"// The following includes are here to provide some constants definitions.\n".as_ptr());
        print_str(source, c"#include \"src/objects/swiss-name-dictionary.h\"\n".as_ptr());
        print_str(source, c"#include \"src/objects/ordered-hash-table.h\"\n".as_ptr());
        print_str(source, c"#include \"src/objects/prototype-info.h\"\n".as_ptr());
        print_str(source, c"\n".as_ptr());
        print_str(source, c"#include \"src/torque/runtime-support.h\"\n".as_ptr());
        print_str(source, c"#include \"tools/debug_helper/debug-macro-shims.h\"\n".as_ptr());
        print_str(source, c"#include \"include/v8-internal.h\"\n".as_ptr());
        print_str(source, c"\n".as_ptr());
        print_str(
            print_str(
                print_str(print_str(source, c"namespace v8 {\n".as_ptr()), c"namespace internal {\n".as_ptr()),
                c"namespace debug_helper_internal {\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
        let header_define: *const i8 = c"V8_GEN_TORQUE_GENERATED_DEBUG_MACROS_H_".as_ptr();
        print_str(print_str(print_str(header, c"#ifndef ".as_ptr()), header_define), c"\n".as_ptr());
        print_str(print_str(print_str(header, c"#define ".as_ptr()), header_define), c"\n\n".as_ptr());
        print_str(header, c"#include \"tools/debug_helper/debug-helper-internal.h\"\n".as_ptr());
        print_str(header, c"#include \"src/numbers/integer-literal.h\"\n".as_ptr());
        print_str(header, c"\n".as_ptr());
        print_str(
            print_str(
                print_str(print_str(header, c"namespace v8 {\n".as_ptr()), c"namespace internal {\n".as_ptr()),
                c"namespace debug_helper_internal {\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn end_debug_macros_file(this: *mut Self) {
        // TODO(torque-builder): Can use builder for debug_macros*_
        let source = (&raw mut (*this).debug_macros_cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
            as *mut basic_ostream;
        let header = (&raw mut (*this).debug_macros_h as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
            as *mut basic_ostream;
        print_str(
            print_str(
                print_str(print_str(source, c"}  // namespace internal\n".as_ptr()), c"}  // namespace v8\n".as_ptr()),
                c"}  // namespace debug_helper_internal\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
        print_str(
            print_str(
                print_str(
                    print_str(header, c"\n}  // namespace internal\n".as_ptr()),
                    c"}  // namespace v8\n".as_ptr(),
                ),
                c"}  // namespace debug_helper_internal\n".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
        print_str(header, c"#endif  // V8_GEN_TORQUE_GENERATED_DEBUG_MACROS_H_\n".as_ptr());
    }
}

/// A constexpr value that only C++ knows.
pub unsafe fn cpp_constant(ret: *mut VisitResult, type_: *const Type, cpp: *const basic_string<i8>) {
    {
        rt::temp!(t, basic_string<i8>);
        VisitResult::construct(ret, type_, {
            if GlobalContext::output_rust() {
                rt::ok!(RustBorder::constant(t.p(), type_, cpp));
            } else {
                <basic_string<i8>>::construct_copy(t.p(), cpp);
            }
            t.live()
        });
    }
}

/// A constexpr string, for a literal in quotes, and back.
pub unsafe fn constexpr_string(ret: *mut basic_string<i8>, quoted: *const basic_string<i8>) {
    if GlobalContext::output_rust() {
        RustBorder::string_literal(ret, quoted);
    } else {
        <basic_string<i8>>::construct_copy(ret, quoted);
    }
}

pub unsafe fn unquote_constexpr_string(ret: *mut basic_string<i8>, value: *const basic_string<i8>) {
    {
        rt::temp!(t, basic_string<i8>);
        string_literal_unquote(ret, {
            if GlobalContext::output_rust() {
                RustBorder::quoted_string(t.p(), value);
            } else {
                <basic_string<i8>>::construct_copy(t.p(), value);
            }
            t.live()
        });
    }
}

impl ImplementationVisitor {
    pub unsafe fn visit_namespace_constant(this: *mut Self, mut decl: *mut NamespaceConstant) {
        rt::local!(signature, Signature);
        Signature::construct_with_n(
            signature,
            &mut rt::scoped(VectorIdentifier_2::new()).0,
            &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
            &mut rt::scoped(ParameterTypes { types: VectorTypePtrAllocator::new(), var_args: false }).0,
            0,
            Value::type_(decl as *const Value),
            &mut rt::scoped(VectorLabelDeclaration::new()).0,
            false,
        );
        let _signature = rt::guard(signature);
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        BindingsManagersScope::construct(bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::local!(f, Function);
        rt::ok!(Self::generate_function(
            f,
            this,
            std::ptr::null_mut::<Class>(),
            NamespaceConstant::external_name(decl),
            signature,
            &rt::scoped(VectorIdentifier_2::new()).0,
            true,
            std::ptr::null_mut::<VectorStringAllocator>()
        ));
        let _f = rt::guard(f);
        Function::print_declaration(f, Self::csa_headerfile(this), Function::AUTOMATIC_INDENTATION);
        {
            rt::temp!(t, function<*const __policy_storage, *mut basic_ostream>);
            rt::ok!(Function::print_definition(
                f,
                Self::csa_ccfile(this),
                {
                    function::<*const __policy_storage, *mut basic_ostream>::construct::<
                        ImplementationVisitorVisitClosure,
                    >(
                        t.p(), ImplementationVisitorVisitClosure { this_: this, decl: &raw mut decl, signature }
                    );
                    t.live()
                },
                0
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitorVisitClosure {
    pub this_: *mut ImplementationVisitor,
    pub decl: *mut *mut NamespaceConstant,
    pub signature: *mut Signature,
}

impl ImplementationVisitorVisitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream) {
        print_str(stream, c"  compiler::CodeAssembler ca_(state_);\n".as_ptr());
        {
            rt::temp!(t, Stack<*const Type>);
            rt::temp!(t_2, CfgAssembler);
            optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_v_move_2(
                &raw mut (*(*this).this_).assembler,
                {
                    CfgAssembler::construct(t_2.p(), {
                        *t.p() = Stack::<*const Type>::new();
                        t.live()
                    });
                    t_2.live()
                },
            );
        }
        rt::local!(expression_result, VisitResult);
        rt::ok!(ImplementationVisitor::visit_expression(
            expression_result,
            (*this).this_,
            NamespaceConstant::body(*(*this).decl)
        ));
        let _expression_result = rt::guard(expression_result);
        rt::local!(return_result, VisitResult);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitor::generate_implicit_convert(
                return_result,
                (*this).this_,
                (*(*this).signature).return_type,
                {
                    VisitResult::construct_copy(t.p(), expression_result);
                    t.live()
                }
            ));
        }
        let _return_result = rt::guard(return_result);
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::emit_constant(
                ImplementationVisitor::rust_file((*this).this_),
                *(*this).decl,
                rt::ok!(CfgAssembler::result(ImplementationVisitor::assembler((*this).this_))),
                return_result
            ));
            optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_2(
                &raw mut (*(*this).this_).assembler,
                NULLOPT,
            );
            return;
        }
        rt::local!(csa_generator, CSAGenerator);
        CSAGenerator::construct(
            csa_generator,
            rt::ok!(CfgAssembler::result(ImplementationVisitor::assembler((*this).this_))),
            stream,
            optional::<BuiltinKind>::from_nullopt_t_builtin_kind(NULLOPT),
        );
        let _csa_generator = rt::guard(csa_generator);
        rt::scoped!(
            Stack<basic_string<i8>>,
            values = {
                rt::temp!(t, Stack<basic_string<i8>>);
                rt::temp!(t_2, OptionalStringStack);
                Stack::<basic_string<i8>>::new_move(OptionalStringStack::deref_mut_6({
                    rt::ok!(CSAGenerator::emit_graph(t_2.p(), csa_generator, {
                        *t.p() = Stack::<basic_string<i8>>::new();
                        t.live()
                    }));
                    t_2.live()
                }))
            }
        );
        optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_2(
            &raw mut (*(*this).this_).assembler,
            NULLOPT,
        );
        print_str(stream, c"  return ".as_ptr());
        {
            rt::temp!(t, VisitResult);
            rt::ok!(CSAGenerator::emit_csa_value(
                {
                    VisitResult::construct_copy(t.p(), return_result);
                    t.live()
                },
                &raw const values,
                stream
            ));
        }
        print_str(stream, c";".as_ptr());
    }
}

pub static IMPLEMENTATION_VISITOR_VISIT_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(
    c"ZN2v88internal6torque21ImplementationVisitor5VisitEPNS1_17NamespaceConstantEE3$_0",
));

impl ImplementationVisitor {
    pub unsafe fn visit_type_alias(this: *mut Self, alias: *mut TypeAlias) {
        if TypeAlias::is_redeclaration(alias) {
            return;
        }
        let class_type: *const ClassType =
            ClassType::dynamic_cast_2(rt::ok!(TypeAlias::type_(alias)) as *const TypeBase);
        if !class_type.is_null() {
            if ClassType::is_extern(class_type)
                && !Namespace::is_default_namespace(AggregateType::nspace(class_type as *const AggregateType))
            {
                {
                    rt::temp!(t, MessageBuilder);
                    error::<*const [i8; 69], *const [i8; 69]>(
                        t.p(),
                        rt::literal(b"extern classes are currently only supported in the default namespace\0"),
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
    pub visitor: *mut ImplementationVisitor,
    pub macro_: *const Macro,
}

impl MacroInliningScope {
    #[inline]
    pub unsafe fn new(visitor: *mut ImplementationVisitor, macro_: *const Macro) -> Self {
        let this = Self { visitor, macro_ };
        if !UnorderedSetMacro::insert_x_macro(&raw mut (*this.visitor).inlining_macros, &raw const macro_).second {
            // Recursive macro expansion would just keep going until stack overflow.
            // To avoid crashes, throw an error immediately.
            {
                report_error_5::<[i8; 25], Macro>(rt::literal(b"Recursive macro call to \0"), macro_);
                return rt::nothing();
            };
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetMacro::erase_k_macro(&raw mut (*(*this).visitor).inlining_macros, &raw const (*this).macro_);
    }
}

impl rt::Destroy for MacroInliningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MacroInliningScope) { MacroInliningScope::destroy(this) }
}

impl ImplementationVisitor {
    pub unsafe fn inline_macro(
        ret: *mut VisitResult,
        this: *mut Self,
        macro_: *mut Macro,
        this_reference: *mut optional_2<LocationReference, OptionalMoveBaseLocationReference>,
        arguments: *const VectorVisitResult,
        label_blocks: *const VectorBlockPtrAllocator_2,
    ) {
        let _macro_inlining_scope = rt::scoped(rt::ok!(MacroInliningScope::new(this, macro_)));
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Macro>(current_scope, macro_);
        let _current_scope = rt::guard(current_scope);
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        BindingsManagersScope::construct(bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, *mut Callable>);
        ContextualVariableScope::<CurrentCallable, *mut Callable>::construct_5::<Macro>(current_callable, macro_);
        let _current_callable = rt::guard(current_callable);
        rt::local!(current_return_value, ContextualVariableScopeCurrentReturnValue);
        ContextualVariableScopeCurrentReturnValue::construct_4(current_return_value);
        let _current_return_value = rt::guard(current_return_value);
        let signature: *const Signature = Callable::signature(macro_ as *const Callable);
        let return_type = (*Callable::signature(macro_ as *const Callable)).return_type;
        let can_return = return_type != rt::ok!(TypeOracle::get_never_type());
        rt::scoped!(
            BlockBindings<LocalValue>,
            parameter_bindings = BlockBindings::<LocalValue>::new(ContextualVariableValueBindingsManager::get())
        );
        rt::scoped!(
            BlockBindings<LocalLabel>,
            label_bindings = BlockBindings::<LocalLabel>::new(ContextualVariableLabelBindingsManager::get())
        );
        // Bind the this for methods. Methods that modify a struct-type "this" must
        // only be called if the this is in a variable, in which case the
        // LocalValue is non-const. Otherwise, the LocalValue used for the parameter
        // binding is const, and thus read-only, which will cause errors if
        // modified, e.g. when called by a struct method that sets the structs
        // fields. This prevents using temporary struct values for anything other
        // than read operations.
        if optional_2::<LocationReference, OptionalMoveBaseLocationReference>::to_bool_2(this_reference) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, LocationReference);
                rt::temp!(t_2, LocalValue);
                rt::ok!(BlockBindings::<LocalValue>::add(
                    &raw mut parameter_bindings,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            *THIS_PARAMETER_NAME.p(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        LocalValue::construct(t_2.p(), {
                            LocationReference::construct_copy(
                                t_3.p(),
                                optional_2::<LocationReference, OptionalMoveBaseLocationReference>::deref_mut_2(
                                    this_reference,
                                ),
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    true
                ));
            }
            // TODO(v8:12261): Tracking 'this'-binding for kythe led to a few weird
            // issues. Review to fully support 'this' in methods.
        }
        let mut count: usize = 0;
        for arg in rt::each(VectorVisitResult::begin_const(arguments).__i, VectorVisitResult::end_const(arguments).__i)
        {
            if optional_2::<LocationReference, OptionalMoveBaseLocationReference>::to_bool_2(this_reference)
                && count == (*signature).implicit_count
            {
                count = count.wrapping_add(1);
            }
            let mark_as_used = (*signature).implicit_count > count;
            let name = *VectorIdentifier_2::index_const(Callable::parameter_names(macro_ as *const Callable), count)
                as *const Identifier;
            count = count.wrapping_add(1);
            let binding: *mut Binding<LocalValue> = {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, LocationReference);
                rt::temp!(t_4, LocalValue);
                rt::ok!(BlockBindings::<LocalValue>::add_identifier(
                    &raw mut parameter_bindings,
                    name,
                    {
                        LocalValue::construct(t_4.p(), {
                            LocationReference::temporary_with_temporary(
                                t_3.p(),
                                {
                                    VisitResult::construct_copy(t.p(), arg);
                                    t.live()
                                },
                                {
                                    add_str(t_2.p(), c"parameter ".as_ptr(), &raw const (*name).value);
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
        let mut i: usize = 0;
        while i < VectorLabelDeclaration::size(&raw const (*signature).labels) {
            let label_info: *const LabelDeclaration =
                VectorLabelDeclaration::index_const(&raw const (*signature).labels, i);
            let binding: *mut Binding<LocalLabel> = {
                rt::temp!(t, VectorTypePtrAllocator);
                rt::temp!(t_2, LocalLabel);
                rt::ok!(BlockBindings::<LocalLabel>::add_identifier(
                    &raw mut label_bindings,
                    (*label_info).name,
                    {
                        *t_2.p() = LocalLabel::new(*VectorBlockPtrAllocator_2::index_const(label_blocks, i), {
                            VectorTypePtrAllocator::construct_copy_2(t.p(), &raw const (*label_info).types);
                            t.live()
                        });
                        t_2.live()
                    },
                    false
                ))
            };
            if GlobalContext::collect_kythe_data() {
                KytheData::add_binding_definition_local_label(binding);
            }
            i += 1;
        }
        let mut macro_end = std::ptr::null_mut::<Block>();
        rt::scoped!(OptionalLocalLabel, macro_end_binding = OptionalLocalLabel::new());
        if can_return {
            rt::local!(stack, Stack<*const Type>);
            Stack::<*const Type>::construct_copy(stack, CfgAssembler::current_stack(Self::assembler(this)));
            let _stack = rt::guard(stack);
            rt::local!(lowered_return_types, VectorTypePtrAllocator);
            rt::ok!(lower_type(lowered_return_types, return_type));
            let _lowered_return_types = rt::guard(lowered_return_types);
            Stack::<*const Type>::push_many(stack, lowered_return_types);
            if !((**(return_type as *const *const TypeVtable)).is_constexpr)(return_type) {
                {
                    rt::temp!(t, VisitResult);
                    Self::set_return_value(this, {
                        VisitResult::construct_with_stack_range(
                            t.p(),
                            return_type,
                            Stack::<*const Type>::top_range(stack, VectorTypePtrAllocator::size(lowered_return_types)),
                        );
                        t.live()
                    });
                }
            }
            // The stack copy used to initialize the _macro_end block is only used
            // as a template for the actual gotos generated by return statements. It
            // doesn't correspond to any real return values, and thus shouldn't contain
            // top types, because these would pollute actual return value types that get
            // unioned with them for return statements, erroneously forcing them to top.
            let mut i: *mut *const Type = Stack::<*const Type>::begin(stack);
            while i != Stack::<*const Type>::end(stack) {
                if TypeBase::is_top_type(*i as *const TypeBase) {
                    *i = TopType::source_type(TopType::cast(*i as *const TypeBase));
                }
                i = i.add(1);
            }
            macro_end = CfgAssembler::new_block(
                Self::assembler(this),
                &mut rt::scoped(OptionalTypePtrStack::from_v(stack)).0,
                false,
            );
            {
                let mut t = rt::room!([*const Type; 1]);
                rt::temp!(t_2, VectorTypePtrAllocator);
                rt::temp!(t_3, LocalLabel);
                OptionalLocalLabel::emplace_local_label(
                    &raw mut macro_end_binding,
                    &mut ContextualVariableLabelBindingsManager::get(),
                    MACRO_END_LABEL_NAME.p(),
                    {
                        *t_3.p() = LocalLabel::new(macro_end, {
                            VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                t_2.p(),
                                initializer_list::<*const Type> {
                                    __begin: {
                                        t = [return_type];
                                        &raw const t
                                    } as *const *const Type,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        });
                        t_3.live()
                    },
                );
            }
        } else {
            {
                rt::temp!(t, VisitResult);
                Self::set_return_value(this, {
                    rt::ok!(VisitResult::never_result(t.p()));
                    t.live()
                });
            }
        }
        let result: *const Type = rt::ok!(Self::visit_statement(
            this,
            *optional::<*mut Statement>::deref_mut_3(&mut Callable::body(macro_ as *const Callable))
        ));
        if Type::is_never(result) {
            if !Type::is_never(return_type) && !Callable::has_returns(macro_ as *const Callable) {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                print_str(
                    print_string(
                        print_str(
                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"macro ".as_ptr(),
                        ),
                        Callable::readable_name(macro_ as *const Callable),
                    ),
                    c" that never returns must have return type never".as_ptr(),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), s);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        } else if Type::is_never(return_type) {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            print_str(
                print_string(
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"macro ".as_ptr(),
                    ),
                    Callable::readable_name(macro_ as *const Callable),
                ),
                c" has implicit return at end of its declartion but return type never".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        } else if !Type::is_void((*Callable::signature(macro_ as *const Callable)).return_type) {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            print_str(
                print_string(
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"macro ".as_ptr(),
                    ),
                    Callable::readable_name(macro_ as *const Callable),
                ),
                c" expects to return a value but doesn't on all paths".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if !Type::is_never(result) {
            rt::ok!(CfgAssembler::goto(Self::assembler(this), macro_end));
        }
        if Callable::has_returns(macro_ as *const Callable) || !Type::is_never(result) {
            CfgAssembler::bind(Self::assembler(this), macro_end);
        }
        Self::get_and_clear_return_value(ret, this);
    }

    pub unsafe fn visit_macro_common(this: *mut Self, macro_: *mut Macro) {
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, *mut Callable>);
        ContextualVariableScope::<CurrentCallable, *mut Callable>::construct_5::<Macro>(current_callable, macro_);
        let _current_callable = rt::guard(current_callable);
        let signature: *const Signature = Callable::signature(macro_ as *const Callable);
        let return_type = (*Callable::signature(macro_ as *const Callable)).return_type;
        let can_return = return_type != rt::ok!(TypeOracle::get_never_type());
        let has_return_value = can_return && return_type != rt::ok!(TypeOracle::get_void_type());
        rt::local!(f, Function);
        rt::ok!(Self::generate_macro_function_declaration(f, this, macro_));
        let _f = rt::guard(f);
        Function::print_declaration(f, Self::csa_headerfile(this), Function::AUTOMATIC_INDENTATION);
        print_str(Self::csa_headerfile(this), c"\n".as_ptr());
        rt::local!(csa_cc, File);
        File::construct(csa_cc, Self::csa_ccfile(this));
        let _csa_cc = rt::guard(csa_cc);
        // Avoid multiple-definition errors since it is possible for multiple
        // generated -inl.inc files to all contain function definitions for the same
        // Torque macro.
        rt::scoped!(optional_2<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>, include_guard = optional_2::<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>::new());
        if matches!((*this).output_type, OutputType::CCDebug) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                optional_2::<IncludeGuardScope, OptionalMoveBaseIncludeGuardScope>::emplace_file(
                    &raw mut include_guard,
                    &mut { csa_cc },
                    {
                        add_move_move(
                            t_3.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"V8_INTERNAL_DEFINED_".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                ((**(macro_ as *const *const CallableVtable)).cc_debug_name)(
                                    t_2.p(),
                                    macro_ as *const Callable,
                                );
                                t_2.live()
                            },
                        );
                        t_3.live()
                    },
                );
            }
        }
        Function::print_begin_definition(f, Self::csa_ccfile(this), 0);
        if matches!((*this).output_type, OutputType::CSA) {
            print_str(Self::csa_ccfile(this), c"  compiler::CodeAssembler ca_(state_);\n".as_ptr());
            print_str(
                Self::csa_ccfile(this),
                c"  compiler::CodeAssembler::SourcePositionScope pos_scope(&ca_);\n".as_ptr(),
            );
        }
        rt::scoped!(Stack<basic_string<i8>>, lowered_parameters = Stack::<basic_string<i8>>::new());
        rt::scoped!(Stack<*const Type>, lowered_parameter_types = Stack::<*const Type>::new());
        rt::scoped!(VectorVisitResult, arguments = VectorVisitResult::new());
        rt::local!(this_reference, optional_2<LocationReference, OptionalMoveBaseLocationReference>);
        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct(this_reference);
        let _this_reference = rt::guard(this_reference);
        let method: *mut Method = Method::dynamic_cast(macro_ as *mut Declarable);
        if !method.is_null() {
            let this_type = Method::aggregate_type(method) as *const Type;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::ok!(Self::lower_parameter(
                    this,
                    this_type,
                    {
                        Self::external_parameter_name(t_2.p(), this, {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                *THIS_PARAMETER_NAME.p(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                    &raw mut lowered_parameters
                ));
            }
            let range: StackRange = {
                rt::temp!(t, VectorTypePtrAllocator);
                Stack::<*const Type>::push_many(&raw mut lowered_parameter_types, {
                    rt::ok!(lower_type(t.p(), this_type));
                    t.live()
                })
            };
            rt::local!(this_result, VisitResult);
            VisitResult::construct_with_stack_range(this_result, this_type, range);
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
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, VisitResult);
                rt::temp!(t_4, LocationReference);
                optional_2::<LocationReference, OptionalMoveBaseLocationReference>::assign_v_move_2(this_reference, {
                    if TypeBase::is_class_type(this_type as *const TypeBase) {
                        LocationReference::temporary_with_temporary(
                            t_4.p(),
                            {
                                VisitResult::construct_copy(t.p(), this_result);
                                t.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_2.p(),
                                    c"this parameter".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            },
                        );
                    } else {
                        LocationReference::variable_access(
                            t_4.p(),
                            {
                                VisitResult::construct_copy(t_3.p(), this_result);
                                t_3.live()
                            },
                            optional::<*mut Binding<LocalValue>>::from_nullopt_t_nullopt_t_3(NULLOPT),
                        );
                    }
                    t_4.live()
                });
            }
        }
        let mut i: usize = 0;
        while i < VectorIdentifier_2::size(&raw const (*Callable::signature(macro_ as *const Callable)).parameter_names)
        {
            'next: {
                if optional_2::<LocationReference, OptionalMoveBaseLocationReference>::to_bool_2(this_reference)
                    && i == (*Callable::signature(macro_ as *const Callable)).implicit_count
                {
                    break 'next;
                }
                let name = &raw const (**VectorIdentifier_2::index_const(
                    Callable::parameter_names(macro_ as *const Callable),
                    i,
                ))
                .value;
                rt::local!(external_name, basic_string<i8>);
                Self::external_parameter_name(external_name, this, name);
                let _external_name = rt::guard(external_name);
                let type_ = *VectorTypePtrAllocator::index_const(
                    Signature::types(Callable::signature(macro_ as *const Callable)),
                    i,
                );
                if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
                    {
                        rt::temp!(t, VisitResult);
                        VectorVisitResult::push_back_move_move_10(&raw mut arguments, {
                            VisitResult::construct(t.p(), type_, external_name);
                            t.live()
                        });
                    }
                } else {
                    rt::ok!(Self::lower_parameter(this, type_, external_name, &raw mut lowered_parameters));
                    let range: StackRange = {
                        rt::temp!(t, VectorTypePtrAllocator);
                        Stack::<*const Type>::push_many(&raw mut lowered_parameter_types, {
                            rt::ok!(lower_type(t.p(), type_));
                            t.live()
                        })
                    };
                    {
                        rt::temp!(t, VisitResult);
                        VectorVisitResult::push_back_move_move_10(&raw mut arguments, {
                            VisitResult::construct_with_stack_range(t.p(), type_, range);
                            t.live()
                        });
                    }
                }
            }
            i += 1;
        }
        {
            rt::temp!(t, Stack<*const Type>);
            rt::temp!(t_2, CfgAssembler);
            optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_v_move_2(&raw mut (*this).assembler, {
                CfgAssembler::construct(t_2.p(), {
                    Stack::<*const Type>::construct_copy(t.p(), &raw const lowered_parameter_types);
                    t.live()
                });
                t_2.live()
            });
        }
        rt::scoped!(VectorBlockPtrAllocator_2, label_blocks = VectorBlockPtrAllocator_2::new());
        for label_info in rt::each(
            VectorLabelDeclaration::begin_const(&raw const (*signature).labels).__i,
            VectorLabelDeclaration::end_const(&raw const (*signature).labels).__i,
        ) {
            rt::scoped!(Stack<*const Type>, label_input_stack = Stack::<*const Type>::new());
            for type_ in rt::values(
                VectorTypePtrAllocator::begin_const(&raw const (*label_info).types).__i,
                VectorTypePtrAllocator::end_const(&raw const (*label_info).types).__i,
            ) {
                {
                    rt::temp!(t, VectorTypePtrAllocator);
                    Stack::<*const Type>::push_many(&raw mut label_input_stack, {
                        rt::ok!(lower_type(t.p(), type_));
                        t.live()
                    });
                }
            }
            let block: *mut Block = CfgAssembler::new_block(
                Self::assembler(this),
                &mut rt::scoped(OptionalTypePtrStack::from_v(&raw mut label_input_stack)).0,
                false,
            );
            VectorBlockPtrAllocator_2::push_back_4(&raw mut label_blocks, block);
        }
        rt::local!(return_value, VisitResult);
        {
            rt::temp!(t, optional_2<LocationReference, OptionalMoveBaseLocationReference>);
            rt::ok!(Self::inline_macro(
                return_value,
                this,
                macro_,
                {
                    optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_copy_location_reference(t.p(), this_reference);
                    t.live()
                },
                &raw const arguments,
                &raw const label_blocks
            ));
        }
        let _return_value = rt::guard(return_value);
        let end: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            rt::ok!(CfgAssembler::goto(Self::assembler(this), end));
        }
        let mut i: usize = 0;
        while i < VectorBlockPtrAllocator_2::size(&raw const label_blocks) {
            {
                let label_block = *VectorBlockPtrAllocator_2::index(&raw mut label_blocks, i);
                let label_info: *const LabelDeclaration =
                    VectorLabelDeclaration::index_const(&raw const (*signature).labels, i);
                CfgAssembler::bind(Self::assembler(this), label_block);
                rt::scoped!(VectorStringAllocator, label_parameter_variables = VectorStringAllocator::new());
                let mut j: usize = 0;
                while j < VectorTypePtrAllocator::size(&raw const (*label_info).types) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::ok!(Self::lower_label_parameter(
                            this,
                            *VectorTypePtrAllocator::index_const(&raw const (*label_info).types, j),
                            {
                                Self::external_label_parameter_name(
                                    t.p(),
                                    this,
                                    &raw const (*(*label_info).name).value,
                                    j,
                                );
                                t.live()
                            },
                            &raw mut label_parameter_variables
                        ));
                    }
                    j += 1;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, VectorStringAllocator);
                    rt::temp!(t_3, GotoExternalInstruction);
                    rt::temp!(t_4, Instruction);
                    rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                        *t_4.p() = Instruction::new_2::<GotoExternalInstruction>({
                            GotoExternalInstruction::construct(
                                t_3.p(),
                                {
                                    Self::external_label_name(t.p(), this, &raw const (*(*label_info).name).value);
                                    t.live()
                                },
                                {
                                    *t_2.p() = VectorStringAllocator::new_move(&raw mut label_parameter_variables);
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
            CfgAssembler::bind(Self::assembler(this), end);
        }
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::emit_macro(
                Self::rust_file(this),
                macro_,
                rt::ok!(CfgAssembler::result(Self::assembler(this))),
                &raw const lowered_parameters,
                if has_return_value { return_value } else { std::ptr::null_mut::<VisitResult>() }
            ));
            optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_2(&raw mut (*this).assembler, NULLOPT);
            return;
        }
        rt::scoped!(OptionalStringStack, values = OptionalStringStack::new());
        if matches!((*this).output_type, OutputType::CCDebug) {
            rt::local!(cc_generator, CCGenerator);
            CCGenerator::construct(
                cc_generator,
                rt::ok!(CfgAssembler::result(Self::assembler(this))),
                Self::csa_ccfile(this),
                true,
            );
            let _cc_generator = rt::guard(cc_generator);
            {
                rt::temp!(t, Stack<basic_string<i8>>);
                rt::temp!(t_2, OptionalStringStack);
                OptionalStringStack::assign_move_string_stack(&raw mut values, {
                    rt::ok!(CCGenerator::emit_graph(t_2.p(), cc_generator, {
                        Stack::<basic_string<i8>>::construct_copy_string(t.p(), &raw const lowered_parameters);
                        t.live()
                    }));
                    t_2.live()
                });
            }
        } else {
            rt::local!(csa_generator, CSAGenerator);
            CSAGenerator::construct(
                csa_generator,
                rt::ok!(CfgAssembler::result(Self::assembler(this))),
                Self::csa_ccfile(this),
                optional::<BuiltinKind>::from_nullopt_t_builtin_kind(NULLOPT),
            );
            let _csa_generator = rt::guard(csa_generator);
            {
                rt::temp!(t, Stack<basic_string<i8>>);
                rt::temp!(t_2, OptionalStringStack);
                OptionalStringStack::assign_move_string_stack(&raw mut values, {
                    rt::ok!(CSAGenerator::emit_graph(t_2.p(), csa_generator, {
                        Stack::<basic_string<i8>>::construct_copy_string(t.p(), &raw const lowered_parameters);
                        t.live()
                    }));
                    t_2.live()
                });
            }
        }
        optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_2(&raw mut (*this).assembler, NULLOPT);
        if has_return_value {
            print_str(Self::csa_ccfile(this), c"  return ".as_ptr());
            if matches!((*this).output_type, OutputType::CCDebug) {
                print_str(Self::csa_ccfile(this), c"{d::MemoryAccessResult::kOk, ".as_ptr());
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(CCGenerator::emit_cc_value(
                        {
                            VisitResult::construct_copy(t.p(), return_value);
                            t.live()
                        },
                        OptionalStringStack::deref_mut(&raw mut values),
                        Self::csa_ccfile(this)
                    ));
                }
                print_str(Self::csa_ccfile(this), c"}".as_ptr());
            } else {
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(CSAGenerator::emit_csa_value(
                        {
                            VisitResult::construct_copy(t.p(), return_value);
                            t.live()
                        },
                        OptionalStringStack::deref_mut(&raw mut values),
                        Self::csa_ccfile(this)
                    ));
                }
            }
            print_str(Self::csa_ccfile(this), c";\n".as_ptr());
        }
        Function::print_end_definition(f, Self::csa_ccfile(this), 0);
        __optional_destruct_base::<IncludeGuardScope>::reset(&raw mut include_guard.base.base.base.base.base.base);
    }

    pub unsafe fn visit_torque_macro(this: *mut Self, macro_: *mut TorqueMacro) {
        rt::ok!(Self::visit_macro_common(this, macro_ as *mut Macro));
    }

    pub unsafe fn visit_method(this: *mut Self, method: *mut Method) {
        rt::ok!(Self::visit_macro_common(this, method as *mut Macro));
    }
}

pub unsafe fn add_parameter(
    ret: *mut basic_string<i8>,
    i: usize,
    builtin: *mut Builtin,
    parameters: *mut Stack<basic_string<i8>>,
    parameter_types: *mut Stack<*const Type>,
    parameter_bindings: *mut BlockBindings<LocalValue>,
    mark_as_used: bool,
) {
    let name = *VectorIdentifier_2::index_const(
        &raw const (*Callable::signature(builtin as *const Callable)).parameter_names,
        i,
    ) as *const Identifier;
    let type_ =
        *VectorTypePtrAllocator::index_const(Signature::types(Callable::signature(builtin as *const Callable)), i);
    {
        rt::temp!(t, basic_string<i8>);
        add_str_move(ret, c"parameter".as_ptr(), {
            to_string_usize(t.p(), i);
            t.live()
        });
    }
    let _external_name = rt::guard(ret);
    {
        rt::temp!(t, basic_string<i8>);
        Stack::<basic_string<i8>>::push(parameters, {
            <basic_string<i8>>::construct_copy(t.p(), ret);
            t.live()
        });
    }
    let range: StackRange = {
        rt::temp!(t, VectorTypePtrAllocator);
        Stack::<*const Type>::push_many(parameter_types, {
            rt::ok!(lower_type(t.p(), type_));
            t.live()
        })
    };
    let binding: *mut Binding<LocalValue> = {
        rt::temp!(t, VisitResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, LocationReference);
        rt::temp!(t_4, LocalValue);
        rt::ok!(BlockBindings::<LocalValue>::add_identifier(
            parameter_bindings,
            name,
            {
                LocalValue::construct(t_4.p(), {
                    LocationReference::temporary_with_temporary(
                        t_3.p(),
                        {
                            VisitResult::construct_with_stack_range(t.p(), type_, range);
                            t.live()
                        },
                        {
                            add_str(t_2.p(), c"parameter ".as_ptr(), &raw const (*name).value);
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
    core::mem::forget(_external_name);
}

impl ImplementationVisitor {
    pub unsafe fn visit_builtin(this: *mut Self, builtin: *mut Builtin) {
        if Callable::is_external(builtin as *const Callable) {
            return;
        }
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Builtin>(current_scope, builtin);
        let _current_scope = rt::guard(current_scope);
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, *mut Callable>);
        ContextualVariableScope::<CurrentCallable, *mut Callable>::construct_5::<Builtin>(current_callable, builtin);
        let _current_callable = rt::guard(current_callable);
        rt::local!(current_return_value, ContextualVariableScopeCurrentReturnValue);
        ContextualVariableScopeCurrentReturnValue::construct_4(current_return_value);
        let _current_return_value = rt::guard(current_return_value);
        let name: *const basic_string<i8> = Callable::external_name(builtin as *const Callable);
        let signature: *const Signature = Callable::signature(builtin as *const Callable);
        print_str(Self::csa_ccfile(this), c"TF_BUILTIN(".as_ptr());
        let begin = basic_ostream::tellp(Self::csa_ccfile(this)).to_i64() as usize;
        print_string(Self::csa_ccfile(this), name);
        let end = basic_ostream::tellp(Self::csa_ccfile(this)).to_i64() as usize;
        if GlobalContext::has_kythe_inline_metadata()
            && ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::has_scope()
        {
            let ident_pos: SourcePosition = Declarable::identifier_position(builtin as *const Declarable);
            let streams = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
            if !streams.is_null() && SourcePosition::is_valid(&raw const ident_pos) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, KytheInlineMetadata);
                    VectorKytheInlineMetadata::push_back_move_move_10(&raw mut (*streams).csa_cc_rules, {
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
                print_str(Self::csa_ccfile(this), c", CodeStubAssembler) {\n".as_ptr()),
                c"  compiler::CodeAssemblerState* state_ = state();".as_ptr(),
            ),
            c"  compiler::CodeAssembler ca_(state());\n".as_ptr(),
        );
        rt::scoped!(Stack<*const Type>, parameter_types = Stack::<*const Type>::new());
        rt::scoped!(Stack<basic_string<i8>>, parameters = Stack::<basic_string<i8>>::new());
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        BindingsManagersScope::construct(bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::scoped!(
            BlockBindings<LocalValue>,
            parameter_bindings = BlockBindings::<LocalValue>::new(ContextualVariableValueBindingsManager::get())
        );
        if Builtin::is_var_args_java_script(builtin) || Builtin::is_fixed_args_java_script(builtin) {
            if Builtin::is_var_args_java_script(builtin) {
                if Signature::explicit_count(signature) > 0 {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error::<*const [i8; 45], *const [i8; 45]>(
                                    t.p(),
                                    rt::literal(b"Cannot mix explicit parameters with varargs.\0"),
                                );
                                t.live()
                            },
                            (**VectorIdentifier_2::index_const(
                                &raw const (*signature).parameter_names,
                                (*signature).implicit_count,
                            ))
                            .base
                            .pos,
                        );
                    }
                }
                print_str(
                    print_str(Self::csa_ccfile(this), c"  TNode<Word32T> argc = UncheckedParameter<Word32T>(".as_ptr()),
                    c"Descriptor::kJSActualArgumentsCount);\n".as_ptr(),
                );
                print_str(
                    Self::csa_ccfile(this),
                    c"  TNode<IntPtrT> arguments_length(ChangeInt32ToIntPtr(UncheckedCast<Int32T>(argc)));\n".as_ptr(),
                );
                print_str(
                    Self::csa_ccfile(this),
                    c"  TNode<RawPtrT> arguments_frame = UncheckedCast<RawPtrT>(LoadFramePointer());\n".as_ptr(),
                );
                print_str(print_str(Self::csa_ccfile(this), c"  TorqueStructArguments torque_arguments(GetFrameArguments(arguments_frame, arguments_length, FrameArgumentsArgcType::kCountIncludesReceiver".as_ptr()), c"));\n".as_ptr());
                print_str(Self::csa_ccfile(this), c"  CodeStubArguments arguments(this, torque_arguments);\n".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(&raw mut parameters, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"torque_arguments.frame".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(&raw mut parameters, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"torque_arguments.base".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(&raw mut parameters, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"torque_arguments.length".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(&raw mut parameters, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"torque_arguments.actual_count".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                let arguments_type: *const Type = rt::ok!(TypeOracle::get_arguments_type());
                let range: StackRange = {
                    rt::temp!(t, VectorTypePtrAllocator);
                    Stack::<*const Type>::push_many(&raw mut parameter_types, {
                        rt::ok!(lower_type(t.p(), arguments_type));
                        t.live()
                    })
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, LocationReference);
                    rt::temp!(t_5, LocalValue);
                    rt::ok!(BlockBindings::<LocalValue>::add(
                        &raw mut parameter_bindings,
                        {
                            <basic_string<i8>>::construct_copy(
                                t.p(),
                                OptionalStringBasicString::deref(&raw const (*signature).arguments_variable),
                            );
                            t.live()
                        },
                        {
                            LocalValue::construct(t_5.p(), {
                                LocationReference::temporary_with_temporary(
                                    t_4.p(),
                                    {
                                        VisitResult::construct_with_stack_range(t_2.p(), arguments_type, range);
                                        t_2.live()
                                    },
                                    {
                                        add_str(
                                            t_3.p(),
                                            c"parameter ".as_ptr(),
                                            OptionalStringBasicString::deref(
                                                &raw const (*signature).arguments_variable,
                                            ),
                                        );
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
            while i < (*signature).implicit_count {
                {
                    let param_name =
                        &raw const (**VectorIdentifier_2::index_const(&raw const (*signature).parameter_names, i))
                            .value;
                    let param_pos =
                        (**VectorIdentifier_2::index_const(&raw const (*signature).parameter_names, i)).base.pos;
                    rt::local!(generated_name, basic_string<i8>);
                    rt::ok!(add_parameter(
                        generated_name,
                        i,
                        builtin,
                        &raw mut parameters,
                        &raw mut parameter_types,
                        &raw mut parameter_bindings,
                        true
                    ));
                    let _generated_name = rt::guard(generated_name);
                    let actual_type =
                        *VectorTypePtrAllocator::index_const(&raw const (*signature).parameter_types.types, i);
                    rt::scoped!(VectorTypePtrAllocator, expected_types = VectorTypePtrAllocator::new());
                    if eq_str(param_name, c"context".as_ptr()) {
                        print_str(
                            print_str(
                                print_string(
                                    print_str(Self::csa_ccfile(this), c"  TNode<NativeContext> ".as_ptr()),
                                    generated_name,
                                ),
                                c" = UncheckedParameter<NativeContext>(".as_ptr(),
                            ),
                            c"Descriptor::kContext);\n".as_ptr(),
                        );
                        print_str(
                            print_string(print_str(Self::csa_ccfile(this), c"  USE(".as_ptr()), generated_name),
                            c");\n".as_ptr(),
                        );
                        VectorTypePtrAllocator::assign_initializer_list_initializer_list(
                            &raw mut expected_types,
                            initializer_list::<*const Type> {
                                __begin: &[
                                    rt::ok!(TypeOracle::get_native_context_type()),
                                    rt::ok!(TypeOracle::get_context_type()),
                                ] as *const [*const Type; 2]
                                    as *const *const Type,
                                __size: 2,
                            },
                        );
                    } else if eq_str(param_name, c"receiver".as_ptr()) {
                        print_str(
                            print_str(
                                print_str(
                                    print_string(
                                        print_str(Self::csa_ccfile(this), c"  TNode<JSAny> ".as_ptr()),
                                        generated_name,
                                    ),
                                    c" = ".as_ptr(),
                                ),
                                if Builtin::is_var_args_java_script(builtin) {
                                    c"arguments.GetReceiver()".as_ptr()
                                } else {
                                    c"UncheckedParameter<JSAny>(Descriptor::kReceiver)".as_ptr()
                                },
                            ),
                            c";\n".as_ptr(),
                        );
                        print_str(
                            print_string(print_str(Self::csa_ccfile(this), c"  USE(".as_ptr()), generated_name),
                            c");\n".as_ptr(),
                        );
                        VectorTypePtrAllocator::assign_initializer_list_initializer_list(
                            &raw mut expected_types,
                            initializer_list::<*const Type> {
                                __begin: &[rt::ok!(TypeOracle::get_js_any_type())] as *const [*const Type; 1]
                                    as *const *const Type,
                                __size: 1,
                            },
                        );
                    } else if eq_str(param_name, c"newTarget".as_ptr()) {
                        print_str(
                            print_str(
                                print_string(
                                    print_str(Self::csa_ccfile(this), c"  TNode<JSAny> ".as_ptr()),
                                    generated_name,
                                ),
                                c" = UncheckedParameter<JSAny>(".as_ptr(),
                            ),
                            c"Descriptor::kJSNewTarget);\n".as_ptr(),
                        );
                        print_str(
                            print_string(print_str(Self::csa_ccfile(this), c"  USE(".as_ptr()), generated_name),
                            c");\n".as_ptr(),
                        );
                        VectorTypePtrAllocator::assign_initializer_list_initializer_list(
                            &raw mut expected_types,
                            initializer_list::<*const Type> {
                                __begin: &[rt::ok!(TypeOracle::get_js_any_type())] as *const [*const Type; 1]
                                    as *const *const Type,
                                __size: 1,
                            },
                        );
                    } else if eq_str(param_name, c"target".as_ptr()) {
                        print_str(
                            print_str(
                                print_string(
                                    print_str(Self::csa_ccfile(this), c"  TNode<JSFunction> ".as_ptr()),
                                    generated_name,
                                ),
                                c" = UncheckedParameter<JSFunction>(".as_ptr(),
                            ),
                            c"Descriptor::kJSTarget);\n".as_ptr(),
                        );
                        print_str(
                            print_string(print_str(Self::csa_ccfile(this), c"  USE(".as_ptr()), generated_name),
                            c");\n".as_ptr(),
                        );
                        VectorTypePtrAllocator::assign_initializer_list_initializer_list(
                            &raw mut expected_types,
                            initializer_list::<*const Type> {
                                __begin: &[rt::ok!(TypeOracle::get_js_function_type())] as *const [*const Type; 1]
                                    as *const *const Type,
                                __size: 1,
                            },
                        );
                    } else {
                        {
                            rt::temp!(t, MessageBuilder);
                            MessageBuilder::position(
                                {
                                    error_i8_6::<32, *const basic_string<i8>, 94, *const basic_string<i8>>(t.p(), rt::literal(b"Unexpected implicit parameter \"\0"), param_name, rt::literal(b"\" for JavaScript calling convention, expected \"context\", \"receiver\", \"target\", or \"newTarget\"\0"));
                                    t.live()
                                },
                                param_pos,
                            );
                        }
                        VectorTypePtrAllocator::assign_initializer_list_initializer_list(
                            &raw mut expected_types,
                            initializer_list::<*const Type> {
                                __begin: &[actual_type] as *const [*const Type; 1] as *const *const Type,
                                __size: 1,
                            },
                        );
                    }
                    if eq_wrap_iter::<*const Type>(
                        find_ptr___wrap_iter_2::<*mut *const Type, *const Type, *const Type>(
                            VectorTypePtrAllocator::begin(&raw mut expected_types),
                            VectorTypePtrAllocator::end(&raw mut expected_types),
                            &raw const actual_type,
                        ),
                        VectorTypePtrAllocator::end(&raw mut expected_types),
                    ) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            let mut t_2 = rt::room!(ListPrintAdaptorTypePrintListClosure);
                            rt::temp!(t_3, MessageBuilder);
                            MessageBuilder::position(
                                {
                                    rt::ok!(error_i8::<
                                        64,
                                        *const basic_string<i8>,
                                        15,
                                        *mut ListPrintAdaptorTypePrintListClosure,
                                        17,
                                        *const Type,
                                        ListPrintAdaptorTypePrintListClosure,
                                        *const Type,
                                    >(
                                        t_3.p(),
                                        rt::literal(
                                            b"According to JavaScript calling convention, expected parameter \0"
                                        ),
                                        param_name,
                                        rt::literal(b" to have type \0"),
                                        {
                                            t_2 = print_list::<*const Type>(&raw const expected_types, {
                                                <basic_string<i8>>::construct_with_s(
                                                    t.p(),
                                                    c" or ".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            });
                                            &raw mut t_2
                                        },
                                        rt::literal(b" but found type \0"),
                                        actual_type
                                    ));
                                    t_3.live()
                                },
                                param_pos,
                            );
                        }
                    }
                }
                i += 1;
            }
            let mut i = (*signature).implicit_count;
            while i < VectorIdentifier_2::size(&raw const (*signature).parameter_names) {
                {
                    let parameter_name =
                        &raw const (**VectorIdentifier_2::index_const(&raw const (*signature).parameter_names, i))
                            .value;
                    let type_ = *VectorTypePtrAllocator::index_const(Signature::types(signature), i);
                    let mark_as_used = (*signature).implicit_count > i;
                    rt::local!(var, basic_string<i8>);
                    rt::ok!(add_parameter(
                        var,
                        i,
                        builtin,
                        &raw mut parameters,
                        &raw mut parameter_types,
                        &raw mut parameter_bindings,
                        mark_as_used
                    ));
                    let _var = rt::guard(var);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(
                                                print_string(
                                                    print_str(
                                                        print_string(
                                                            print_str(Self::csa_ccfile(this), c"  ".as_ptr()),
                                                            {
                                                                rt::ok!(Type::get_generated_type_name(t.p(), type_));
                                                                t.live()
                                                            },
                                                        ),
                                                        c" ".as_ptr(),
                                                    ),
                                                    var,
                                                ),
                                                c" = ".as_ptr(),
                                            ),
                                            c"UncheckedParameter<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::get_generated_t_node_type_name(t_2.p(), type_));
                                            t_2.live()
                                        },
                                    ),
                                    c">(Descriptor::k".as_ptr(),
                                ),
                                {
                                    camelify_string(t_3.p(), parameter_name);
                                    t_3.live()
                                },
                            ),
                            c");\n".as_ptr(),
                        );
                    }
                    print_str(
                        print_string(print_str(Self::csa_ccfile(this), c"  USE(".as_ptr()), var),
                        c");\n".as_ptr(),
                    );
                }
                i += 1;
            }
        } else {
            let mut i: usize = 0;
            while i < VectorIdentifier_2::size(&raw const (*signature).parameter_names) {
                {
                    let parameter_name =
                        &raw const (**VectorIdentifier_2::index_const(&raw const (*signature).parameter_names, i))
                            .value;
                    let type_ = *VectorTypePtrAllocator::index_const(Signature::types(signature), i);
                    let mark_as_used = (*signature).implicit_count > i;
                    rt::local!(var, basic_string<i8>);
                    rt::ok!(add_parameter(
                        var,
                        i,
                        builtin,
                        &raw mut parameters,
                        &raw mut parameter_types,
                        &raw mut parameter_bindings,
                        mark_as_used
                    ));
                    let _var = rt::guard(var);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(
                                                print_string(
                                                    print_str(
                                                        print_string(
                                                            print_str(Self::csa_ccfile(this), c"  ".as_ptr()),
                                                            {
                                                                rt::ok!(Type::get_generated_type_name(t.p(), type_));
                                                                t.live()
                                                            },
                                                        ),
                                                        c" ".as_ptr(),
                                                    ),
                                                    var,
                                                ),
                                                c" = ".as_ptr(),
                                            ),
                                            c"UncheckedParameter<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::get_generated_t_node_type_name(t_2.p(), type_));
                                            t_2.live()
                                        },
                                    ),
                                    c">(Descriptor::k".as_ptr(),
                                ),
                                {
                                    camelify_string(t_3.p(), parameter_name);
                                    t_3.live()
                                },
                            ),
                            c");\n".as_ptr(),
                        );
                    }
                    print_str(
                        print_string(print_str(Self::csa_ccfile(this), c"  USE(".as_ptr()), var),
                        c");\n".as_ptr(),
                    );
                }
                i += 1;
            }
        }
        if {
            rt::temp!(t, OptionalStringBasicString);
            OptionalStringBasicString::to_bool({
                Builtin::use_counter_name(t.p(), builtin);
                t.live()
            })
        } {
            {
                rt::temp!(t, OptionalStringBasicString);
                print_str(
                    print_string(
                        print_str(
                            print_str(
                                print_str(Self::csa_ccfile(this), c"  CodeStubAssembler(state_).CallRuntime(".as_ptr()),
                                c"Runtime::kIncrementUseCounter, parameter0, ".as_ptr(),
                            ),
                            c"CodeStubAssembler(state_).SmiConstant(".as_ptr(),
                        ),
                        OptionalStringBasicString::deref_mut_6({
                            Builtin::use_counter_name(t.p(), builtin);
                            t.live()
                        }),
                    ),
                    c"));\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, Stack<*const Type>);
            rt::temp!(t_2, CfgAssembler);
            optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_v_move_2(&raw mut (*this).assembler, {
                CfgAssembler::construct(t_2.p(), {
                    Stack::<*const Type>::construct_copy(t.p(), &raw const parameter_types);
                    t.live()
                });
                t_2.live()
            });
        }
        let body_result: *const Type = rt::ok!(Self::visit_statement(
            this,
            *optional::<*mut Statement>::deref_mut_3(&mut Callable::body(builtin as *const Callable))
        ));
        if body_result != rt::ok!(TypeOracle::get_never_type()) {
            {
                report_error::<*const [i8; 59], *const [i8; 59]>(rt::literal(
                    b"control reaches end of builtin, expected return of a value\0",
                ));
                return rt::nothing();
            };
        }
        if GlobalContext::output_rust() {
            rt::ok!(RustGenerator::emit_builtin(
                Self::rust_file(this),
                builtin,
                rt::ok!(CfgAssembler::result(Self::assembler(this)))
            ));
            optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_2(&raw mut (*this).assembler, NULLOPT);
            return;
        }
        rt::local!(csa_generator, CSAGenerator);
        CSAGenerator::construct(
            csa_generator,
            rt::ok!(CfgAssembler::result(Self::assembler(this))),
            Self::csa_ccfile(this),
            optional::<BuiltinKind>::from_v(Builtin::kind(builtin)),
        );
        let _csa_generator = rt::guard(csa_generator);
        {
            rt::temp!(t, Stack<basic_string<i8>>);
            rt::temp!(t_2, OptionalStringStack);
            rt::ok!(CSAGenerator::emit_graph(t_2.p(), csa_generator, {
                Stack::<basic_string<i8>>::construct_copy_string(t.p(), &raw const parameters);
                t.live()
            }));
            t_2.live();
        }
        optional_2::<CfgAssembler, OptionalMoveBaseCfgAssembler>::assign_2(&raw mut (*this).assembler, NULLOPT);
        print_str(Self::csa_ccfile(this), c"}\n\n".as_ptr());
    }

    pub unsafe fn visit_var_declaration_statement(this: *mut Self, stmt: *mut VarDeclarationStatement) -> *const Type {
        rt::scoped!(
            BlockBindings<LocalValue>,
            block_bindings = BlockBindings::<LocalValue>::new(ContextualVariableValueBindingsManager::get())
        );
        rt::ok!(Self::visit_var_declaration_statement_with_block_bindings(this, stmt, &raw mut block_bindings))
    }

    pub unsafe fn visit_var_declaration_statement_with_block_bindings(
        this: *mut Self,
        stmt: *mut VarDeclarationStatement,
        block_bindings: *mut BlockBindings<LocalValue>,
    ) -> *const Type {
        // const qualified variables are required to be initialized properly.
        if (*stmt).const_qualified && !(*stmt).initializer.to_bool() {
            {
                report_error_i8_5::<17, *mut *mut Identifier, 22, *mut *mut Identifier>(
                    rt::literal(b"local constant \"\0"),
                    &raw mut (*stmt).name,
                    rt::literal(b"\" is not initialized.\0"),
                );
                return rt::nothing();
            };
        }
        let mut type_: optional<*const Type> = optional::<*const Type>::new_3();
        if (*stmt).type_.to_bool() {
            type_ = optional::<*const Type>::from_v(rt::ok!(TypeVisitor::compute_type(
                *optional::<*mut TypeExpression>::deref_mut(&raw mut (*stmt).type_)
            )));
        }
        rt::scoped!(optional_2<VisitResult, OptionalMoveBaseVisitResult>, init_result = optional_2::<VisitResult, OptionalMoveBaseVisitResult>::new());
        if (*stmt).initializer.to_bool() {
            rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
            {
                rt::temp!(t, VisitResult);
                optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(&raw mut init_result, {
                    rt::ok!(Self::visit_expression(
                        t.p(),
                        this,
                        *optional::<*mut Expression>::deref_mut(&raw mut (*stmt).initializer)
                    ));
                    t.live()
                });
            }
            if type_.to_bool() {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(&raw mut init_result, {
                        rt::ok!(Self::generate_implicit_convert(
                            t_2.p(),
                            this,
                            *optional::<*const Type>::deref_mut(&raw mut type_),
                            {
                                VisitResult::construct_copy(
                                    t.p(),
                                    optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_mut_2(
                                        &raw mut init_result,
                                    ),
                                );
                                t.live()
                            }
                        ));
                        t_2.live()
                    });
                }
            }
            type_ = optional::<*const Type>::from_v(VisitResult::type_(optional_2::<
                VisitResult,
                OptionalMoveBaseVisitResult,
            >::arrow_mut(&raw mut init_result)));
            let object = *optional::<*const Type>::deref_mut(&raw mut type_);
            if ((**(object as *const *const TypeVtable)).is_constexpr)(object) && !(*stmt).const_qualified {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MessageBuilder);
                    {
                        MessageBuilder::throw(MessageBuilder::position(
                            {
                                error_i8_3::<
                                    44,
                                    *mut basic_string<i8>,
                                    22,
                                    *mut basic_string<i8>,
                                    3,
                                    *mut basic_string<i8>,
                                    basic_string<i8>,
                                >(
                                    t_2.p(),
                                    rt::literal(b"Use 'const' instead of 'let' for variable '\0"),
                                    &raw mut (*(*stmt).name).value,
                                    rt::literal(b"' of constexpr type '\0"),
                                    {
                                        rt::ok!(Type::to_string(
                                            t.p(),
                                            *optional::<*const Type>::deref_mut(&raw mut type_)
                                        ));
                                        t.live()
                                    },
                                    rt::literal(b"'.\0"),
                                );
                                t_2.live()
                            },
                            (*(*stmt).name).base.pos,
                        ));
                        return rt::nothing();
                    }
                }
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(&raw mut init_result, {
                    rt::ok!(ImplementationVisitorStackScope::yield_(t_2.p(), &raw mut scope, {
                        VisitResult::construct_copy(
                            t.p(),
                            optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_mut_2(&raw mut init_result),
                        );
                        t.live()
                    }));
                    t_2.live()
                });
            }
        } else {
            let object = *optional::<*const Type>::deref_mut(&raw mut type_);
            if ((**(object as *const *const TypeVtable)).is_constexpr)(object) {
                {
                    report_error::<*const [i8; 40], *const [i8; 40]>(rt::literal(
                        b"constexpr variables need an initializer\0",
                    ));
                    return rt::nothing();
                };
            }
            rt::local!(lowered_types, VectorTypePtrAllocator);
            rt::ok!(lower_type(lowered_types, *optional::<*const Type>::deref_mut(&raw mut type_)));
            let _lowered_types = rt::guard(lowered_types);
            for t in rt::values(
                VectorTypePtrAllocator::begin(lowered_types).__i,
                VectorTypePtrAllocator::end(lowered_types).__i,
            ) {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, PushUninitializedInstruction);
                    rt::temp!(t_10, Instruction);
                    rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                        *t_10.p() = Instruction::new::<PushUninitializedInstruction>({
                            *t_9.p() = PushUninitializedInstruction::new(TypeOracle::get_top_type(
                                {
                                    add_move_move(
                                        t_8.p(),
                                        {
                                            add_move_str(
                                                t_6.p(),
                                                {
                                                    add_move_move(
                                                        t_5.p(),
                                                        {
                                                            add_move_str(
                                                                t_3.p(),
                                                                {
                                                                    add_str(
                                                                        t_2.p(),
                                                                        c"uninitialized variable '".as_ptr(),
                                                                        &raw const (*(*stmt).name).value,
                                                                    );
                                                                    t_2.live()
                                                                },
                                                                c"' of type ".as_ptr(),
                                                            );
                                                            t_3.live()
                                                        },
                                                        {
                                                            rt::ok!(Type::to_string(t_4.p(), t));
                                                            t_4.live()
                                                        },
                                                    );
                                                    t_5.live()
                                                },
                                                c" originally defined at ".as_ptr(),
                                            );
                                            t_6.live()
                                        },
                                        {
                                            position_as_string(t_7.p(), (*stmt).base.base.pos);
                                            t_7.live()
                                        },
                                    );
                                    t_8.live()
                                },
                                t,
                            ) as *const Type);
                            t_9.live()
                        });
                        t_10.live()
                    }));
                }
            }
            {
                rt::temp!(t, VisitResult);
                optional_2::<VisitResult, OptionalMoveBaseVisitResult>::assign_v_move_2(&raw mut init_result, {
                    VisitResult::construct_with_stack_range(
                        t.p(),
                        *optional::<*const Type>::deref_mut(&raw mut type_),
                        CfgAssembler::top_range(Self::assembler(this), VectorTypePtrAllocator::size(lowered_types)),
                    );
                    t.live()
                });
            }
        }
        rt::local!(ref_, LocationReference);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, VisitResult);
            if (*stmt).const_qualified {
                LocationReference::temporary_with_temporary(
                    ref_,
                    {
                        VisitResult::construct_copy(
                            t.p(),
                            optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_mut_2(&raw mut init_result),
                        );
                        t.live()
                    },
                    {
                        add_str(t_2.p(), c"const ".as_ptr(), &raw const (*(*stmt).name).value);
                        t_2.live()
                    },
                );
            } else {
                LocationReference::variable_access(
                    ref_,
                    {
                        VisitResult::construct_copy(
                            t_3.p(),
                            optional_2::<VisitResult, OptionalMoveBaseVisitResult>::deref_mut_2(&raw mut init_result),
                        );
                        t_3.live()
                    },
                    optional::<*mut Binding<LocalValue>>::from_nullopt_t_nullopt_t_3(NULLOPT),
                );
            }
        }
        let _ref = rt::guard(ref_);
        {
            rt::temp!(t, LocationReference);
            rt::temp!(t_2, LocalValue);
            rt::ok!(BlockBindings::<LocalValue>::add_identifier(
                block_bindings,
                (*stmt).name,
                {
                    LocalValue::construct(t_2.p(), {
                        LocationReference::construct_move(t.p(), ref_);
                        t.live()
                    });
                    t_2.live()
                },
                false
            ));
        }
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_tail_call_statement(this: *mut Self, stmt: *mut TailCallStatement) -> *const Type {
        rt::temp!(t, VisitResult);
        VisitResult::type_({
            rt::ok!(Self::visit_call_expression(t.p(), this, (*stmt).call, true));
            t.live()
        })
    }

    pub unsafe fn visit_conditional_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut ConditionalExpression,
    ) {
        let true_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                false,
            )
        };
        let false_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                false,
            )
        };
        let done_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        let true_conversion_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        rt::ok!(Self::generate_expression_branch(this, (*expr).condition, true_block, false_block));
        *ret = VisitResult::new();
        let _left = rt::guard(ret);
        rt::scoped!(VisitResult, right = VisitResult::new());
        {
            // The code for both paths of the conditional need to be generated first
            // before evaluating the conditional expression because the common type of
            // the result of both the true and false of the condition needs to be known
            // to convert both branches to a common type.
            CfgAssembler::bind(Self::assembler(this), true_block);
            rt::scoped!(ImplementationVisitorStackScope, left_scope = ImplementationVisitorStackScope::new(this));
            {
                rt::temp!(t, VisitResult);
                VisitResult::assign_move(ret, {
                    rt::ok!(Self::visit_expression(t.p(), this, (*expr).if_true));
                    t.live()
                });
            }
            rt::ok!(CfgAssembler::goto(Self::assembler(this), true_conversion_block));
            let common_type: *const Type;
            {
                CfgAssembler::bind(Self::assembler(this), false_block);
                rt::scoped!(ImplementationVisitorStackScope, right_scope = ImplementationVisitorStackScope::new(this));
                {
                    rt::temp!(t, VisitResult);
                    VisitResult::assign_move(&raw mut right, {
                        rt::ok!(Self::visit_expression(t.p(), this, (*expr).if_false));
                        t.live()
                    });
                }
                common_type =
                    rt::ok!(Self::get_common_type(this, VisitResult::type_(ret), VisitResult::type_(&raw const right)));
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_3, VisitResult);
                    VisitResult::assign_move(&raw mut right, {
                        rt::ok!(ImplementationVisitorStackScope::yield_(t_3.p(), &raw mut right_scope, {
                            rt::ok!(Self::generate_implicit_convert(t_2.p(), this, common_type, {
                                VisitResult::construct_copy(t.p(), &raw const right);
                                t.live()
                            }));
                            t_2.live()
                        }));
                        t_3.live()
                    });
                }
                rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
            }
            CfgAssembler::bind(Self::assembler(this), true_conversion_block);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, VisitResult);
                VisitResult::assign_move(ret, {
                    rt::ok!(ImplementationVisitorStackScope::yield_(t_3.p(), &raw mut left_scope, {
                        rt::ok!(Self::generate_implicit_convert(t_2.p(), this, common_type, {
                            VisitResult::construct_copy(t.p(), ret);
                            t.live()
                        }));
                        t_2.live()
                    }));
                    t_3.live()
                });
            }
            rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
        }
        CfgAssembler::bind(Self::assembler(this), done_block);
        let _cmp: bool = cmp_eq_impl_visit_result(ret, &raw const right);
        rt::check!(_cmp, v8_fatal, c"left == right");
        core::mem::forget(_left);
    }

    pub unsafe fn visit_logical_or_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut LogicalOrExpression) {
        rt::scoped!(ImplementationVisitorStackScope, outer_scope = ImplementationVisitorStackScope::new(this));
        rt::local!(left_result, VisitResult);
        rt::ok!(Self::visit_expression(left_result, this, (*expr).left));
        let _left_result = rt::guard(left_result);
        if Type::is_constexpr_bool(VisitResult::type_(left_result)) {
            rt::local!(right_result, VisitResult);
            rt::ok!(Self::visit_expression(right_result, this, (*expr).right));
            let _right_result = rt::guard(right_result);
            if !Type::is_constexpr_bool(VisitResult::type_(right_result)) {
                {
                    report_error::<*const [i8; 63], *const [i8; 63]>(rt::literal(
                        b"expected type constexpr bool on right-hand side of operator ||\0",
                    ));
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                VisitResult::construct(ret, rt::ok!(TypeOracle::get_constexpr_bool_type()), {
                    add_move_str(
                        t_5.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_move(
                                                t_4.p(),
                                                {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                },
                                                VisitResult::constexpr_value(left_result),
                                            );
                                            t_4.live()
                                        },
                                        c" || ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                VisitResult::constexpr_value(right_result),
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    t_5.live()
                });
            }
            return;
        }
        let true_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        let false_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        let done_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            VisitResult::assign_move(left_result, {
                rt::ok!(Self::generate_implicit_convert(t_2.p(), this, rt::ok!(TypeOracle::get_bool_type()), {
                    VisitResult::construct_copy(t.p(), left_result);
                    t.live()
                }));
                t_2.live()
            });
        }
        rt::ok!(Self::generate_branch(this, left_result, true_block, false_block));
        CfgAssembler::bind(Self::assembler(this), true_block);
        rt::local!(true_result, VisitResult);
        rt::ok!(Self::generate_bool_constant(true_result, this, true));
        let _true_result = rt::guard(true_result);
        rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
        CfgAssembler::bind(Self::assembler(this), false_block);
        rt::scoped!(VisitResult, false_result = VisitResult::new());
        {
            rt::scoped!(
                ImplementationVisitorStackScope,
                false_block_scope = ImplementationVisitorStackScope::new(this)
            );
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, VisitResult);
                VisitResult::assign_move(&raw mut false_result, {
                    rt::ok!(ImplementationVisitorStackScope::yield_(t_3.p(), &raw mut false_block_scope, {
                        rt::ok!(Self::generate_implicit_convert(
                            t_2.p(),
                            this,
                            rt::ok!(TypeOracle::get_bool_type()),
                            {
                                rt::ok!(Self::visit_expression(t.p(), this, (*expr).right));
                                t.live()
                            }
                        ));
                        t_2.live()
                    }));
                    t_3.live()
                });
            }
        }
        rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
        CfgAssembler::bind(Self::assembler(this), done_block);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut outer_scope, {
                VisitResult::construct_copy(t.p(), true_result);
                t.live()
            }));
        }
    }

    pub unsafe fn visit_logical_and_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut LogicalAndExpression,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, outer_scope = ImplementationVisitorStackScope::new(this));
        rt::local!(left_result, VisitResult);
        rt::ok!(Self::visit_expression(left_result, this, (*expr).left));
        let _left_result = rt::guard(left_result);
        if Type::is_constexpr_bool(VisitResult::type_(left_result)) {
            rt::local!(right_result, VisitResult);
            rt::ok!(Self::visit_expression(right_result, this, (*expr).right));
            let _right_result = rt::guard(right_result);
            if !Type::is_constexpr_bool(VisitResult::type_(right_result)) {
                {
                    report_error::<*const [i8; 63], *const [i8; 63]>(rt::literal(
                        b"expected type constexpr bool on right-hand side of operator &&\0",
                    ));
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                VisitResult::construct(ret, rt::ok!(TypeOracle::get_constexpr_bool_type()), {
                    add_move_str(
                        t_5.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_move(
                                                t_4.p(),
                                                {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                },
                                                VisitResult::constexpr_value(left_result),
                                            );
                                            t_4.live()
                                        },
                                        c" && ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                VisitResult::constexpr_value(right_result),
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    t_5.live()
                });
            }
            return;
        }
        let true_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        let false_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        let done_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            VisitResult::assign_move(left_result, {
                rt::ok!(Self::generate_implicit_convert(t_2.p(), this, rt::ok!(TypeOracle::get_bool_type()), {
                    VisitResult::construct_copy(t.p(), left_result);
                    t.live()
                }));
                t_2.live()
            });
        }
        rt::ok!(Self::generate_branch(this, left_result, true_block, false_block));
        CfgAssembler::bind(Self::assembler(this), true_block);
        rt::scoped!(VisitResult, true_result = VisitResult::new());
        {
            rt::scoped!(ImplementationVisitorStackScope, true_block_scope = ImplementationVisitorStackScope::new(this));
            rt::local!(right_result, VisitResult);
            rt::ok!(Self::visit_expression(right_result, this, (*expr).right));
            let _right_result = rt::guard(right_result);
            if !Self::try_get_source_for_bitfield_expression(this, (*expr).left).is_null()
                && !Self::try_get_source_for_bitfield_expression(this, (*expr).right).is_null()
                && eq(
                    &raw const (*Self::try_get_source_for_bitfield_expression(this, (*expr).left)).value,
                    &raw const (*Self::try_get_source_for_bitfield_expression(this, (*expr).right)).value,
                )
            {
                {
                    rt::temp!(t, MessageBuilder);
                    lint_2::<107>(t.p(), rt::literal(b"Please use & rather than && when checking multiple bitfield values, to avoid complexity in generated code.\0"));
                    t.live();
                }
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, VisitResult);
                VisitResult::assign_move(&raw mut true_result, {
                    rt::ok!(ImplementationVisitorStackScope::yield_(t_3.p(), &raw mut true_block_scope, {
                        rt::ok!(Self::generate_implicit_convert(
                            t_2.p(),
                            this,
                            rt::ok!(TypeOracle::get_bool_type()),
                            {
                                VisitResult::construct_copy(t.p(), right_result);
                                t.live()
                            }
                        ));
                        t_2.live()
                    }));
                    t_3.live()
                });
            }
        }
        rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
        CfgAssembler::bind(Self::assembler(this), false_block);
        rt::local!(false_result, VisitResult);
        rt::ok!(Self::generate_bool_constant(false_result, this, false));
        let _false_result = rt::guard(false_result);
        rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
        CfgAssembler::bind(Self::assembler(this), done_block);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut outer_scope, {
                VisitResult::construct_copy(t.p(), &raw const true_result);
                t.live()
            }));
        }
    }

    pub unsafe fn visit_increment_decrement_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut IncrementDecrementExpression,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        rt::local!(location_ref, LocationReference);
        rt::ok!(Self::get_location_reference(location_ref, this, (*expr).location));
        let _location_ref = rt::guard(location_ref);
        rt::local!(current_value, VisitResult);
        rt::ok!(Self::generate_fetch_from_location(current_value, this, location_ref));
        let _current_value = rt::guard(current_value);
        rt::local!(one, VisitResult);
        {
            rt::temp!(t, basic_string<i8>);
            VisitResult::construct(one, rt::ok!(TypeOracle::get_const_int31_type()), {
                <basic_string<i8>>::construct_with_s(t.p(), c"1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let _one = rt::guard(one);
        rt::scoped!(Arguments, args = Arguments::new());
        {
            rt::temp!(t, [VisitResult; 2]);
            rt::temp!(t_2, VisitResultVector);
            VisitResultVector::assign_move(&raw mut args.parameters, {
                VisitResultVector::construct(
                    t_2.p(),
                    initializer_list::<VisitResult> {
                        __begin: {
                            {
                                let a = t.p() as *mut VisitResult;
                                VisitResult::construct_copy(a, current_value);

                                VisitResult::construct_copy(a.add(1), one);
                            }
                            t.live()
                        } as *const VisitResult,
                        __size: 2,
                    },
                );
                t_2.live()
            });
        }
        let mut assignment_value = rt::room!(VisitResult);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, Arguments);
            rt::temp!(t_3, VectorTypePtrAllocator);
            rt::ok!(Self::generate_call(
                &raw mut assignment_value,
                this,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        if matches!((*expr).op, IncrementDecrementOperator::Increment) {
                            rt::literal(b"+\0")
                        } else {
                            rt::literal(b"-\0")
                        } as *const i8,
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    Arguments::construct_copy(t_2.p(), &raw const args);
                    t_2.live()
                },
                {
                    *t_3.p() = VectorTypePtrAllocator::new();
                    t_3.live()
                },
                false
            ));
        }
        let _assignment_value = rt::guard(&raw mut assignment_value);
        rt::ok!(Self::generate_assign_to_location(this, location_ref, &raw const assignment_value));
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                VisitResult::construct_copy(
                    t.p(),
                    if (*expr).postfix { current_value } else { &raw mut assignment_value },
                );
                t.live()
            }));
        }
    }

    pub unsafe fn visit_assignment_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut AssignmentExpression) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        rt::local!(location_ref, LocationReference);
        rt::ok!(Self::get_location_reference(location_ref, this, (*expr).location));
        let _location_ref = rt::guard(location_ref);
        rt::scoped!(VisitResult, assignment_value = VisitResult::new());
        if OptionalStringBasicString::to_bool(&raw const (*expr).op) {
            rt::local!(location_value, VisitResult);
            rt::ok!(Self::generate_fetch_from_location(location_value, this, location_ref));
            let _location_value = rt::guard(location_value);
            {
                rt::temp!(t, VisitResult);
                VisitResult::assign_move(&raw mut assignment_value, {
                    rt::ok!(Self::visit_expression(t.p(), this, (*expr).value));
                    t.live()
                });
            }
            rt::scoped!(Arguments, args = Arguments::new());
            {
                rt::temp!(t, [VisitResult; 2]);
                rt::temp!(t_2, VisitResultVector);
                VisitResultVector::assign_move(&raw mut args.parameters, {
                    VisitResultVector::construct(
                        t_2.p(),
                        initializer_list::<VisitResult> {
                            __begin: {
                                {
                                    let a = t.p() as *mut VisitResult;
                                    VisitResult::construct_copy(a, location_value);

                                    VisitResult::construct_copy(a.add(1), &raw const assignment_value);
                                }
                                t.live()
                            } as *const VisitResult,
                            __size: 2,
                        },
                    );
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, Arguments);
                rt::temp!(t_3, VectorTypePtrAllocator);
                rt::temp!(t_4, VisitResult);
                VisitResult::assign_move(&raw mut assignment_value, {
                    rt::ok!(Self::generate_call(
                        t_4.p(),
                        this,
                        {
                            <basic_string<i8>>::construct_copy(
                                t.p(),
                                OptionalStringBasicString::deref_mut(&raw mut (*expr).op),
                            );
                            t.live()
                        },
                        {
                            Arguments::construct_copy(t_2.p(), &raw const args);
                            t_2.live()
                        },
                        {
                            *t_3.p() = VectorTypePtrAllocator::new();
                            t_3.live()
                        },
                        false
                    ));
                    t_4.live()
                });
            }
            rt::ok!(Self::generate_assign_to_location(this, location_ref, &raw const assignment_value));
        } else {
            {
                rt::temp!(t, VisitResult);
                VisitResult::assign_move(&raw mut assignment_value, {
                    rt::ok!(Self::visit_expression(t.p(), this, (*expr).value));
                    t.live()
                });
            }
            rt::ok!(Self::generate_assign_to_location(this, location_ref, &raw const assignment_value));
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                VisitResult::construct_copy(t.p(), &raw const assignment_value);
                t.live()
            }));
        }
    }

    pub unsafe fn visit_floating_point_literal_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut FloatingPointLiteralExpression,
    ) {
        let result_type: *const Type = rt::ok!(TypeOracle::get_const_float64_type());
        if GlobalContext::output_rust() {
            {
                rt::temp!(t, basic_string<i8>);
                VisitResult::construct(ret, result_type, {
                    RustBorder::literal_f64(t.p(), (*expr).value);
                    t.live()
                });
            }
            return;
        }
        rt::local!(str_, basic_stringstream);
        basic_stringstream::construct(str_);
        let _str = rt::guard(str_);
        basic_ostream::shl_f64(
            print___iom_t5(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                setprecision(15 + 1),
            ),
            (*expr).value,
        );
        {
            rt::temp!(t, basic_string<i8>);
            VisitResult::construct(ret, result_type, {
                basic_stringstream::str(t.p(), str_);
                t.live()
            });
        }
    }

    pub unsafe fn visit_integer_literal_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut IntegerLiteralExpression,
    ) {
        let result_type: *const Type = rt::ok!(TypeOracle::get_integer_literal_type());
        if GlobalContext::output_rust() {
            {
                rt::temp!(t, basic_string<i8>);
                VisitResult::construct(ret, result_type, {
                    RustBorder::literal(t.p(), &raw const (*expr).value);
                    t.live()
                });
            }
            return;
        }
        rt::local!(str_, basic_stringstream);
        basic_stringstream::construct(str_);
        let _str = rt::guard(str_);
        print_str(
            basic_ostream::shl_2(
                basic_ostream::shl_usize(
                    basic_ostream::shl_2(
                        print_str(
                            print_str(
                                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"IntegerLiteral(".as_ptr(),
                            ),
                            if (*expr).value.is_negative() { c"true, 0x".as_ptr() } else { c"false, 0x".as_ptr() },
                        ),
                        Some(hex),
                    ),
                    (*expr).value.absolute_value(),
                ),
                Some(dec),
            ),
            c"ull)".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            VisitResult::construct(ret, result_type, {
                basic_stringstream::str(t.p(), str_);
                t.live()
            });
        }
    }

    pub unsafe fn visit_assume_type_impossible_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut AssumeTypeImpossibleExpression,
    ) {
        rt::ok!(Self::visit_expression(ret, this, (*expr).expression));
        let _result = rt::guard(ret);
        let result_type: *const Type =
            rt::ok!(subtract_type(VisitResult::type_(ret), rt::ok!(TypeVisitor::compute_type((*expr).excluded_type))));
        if Type::is_never(result_type) {
            {
                report_error::<*const [i8; 17], *const [i8; 17]>(rt::literal(b"unreachable code\0"));
                return rt::nothing();
            };
        }
        let _cmp: bool = {
            rt::temp!(t, VectorTypePtrAllocator);
            let mut t_3 = rt::room!([*const Type; 1]);
            rt::temp!(t_2, VectorTypePtrAllocator);
            cmp_eq_impl_type(
                {
                    rt::ok!(lower_type(t.p(), result_type));
                    t.live()
                },
                {
                    VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*const Type> {
                            __begin: {
                                t_3 = [result_type];
                                &raw const t_3
                            } as *const *const Type,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            )
        };
        rt::check!(_cmp, v8_fatal, c"LowerType(result_type) == TypeVector{result_type}");
        rt::ok!(CfgAssembler::emit(
            Self::assembler(this),
            &mut rt::scoped(Instruction::new::<UnsafeCastInstruction>(
                &mut rt::scoped(UnsafeCastInstruction::new(result_type)).0
            ))
            .0
        ));
        VisitResult::set_type(ret, result_type);
        core::mem::forget(_result);
    }

    pub unsafe fn visit_string_literal_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut StringLiteralExpression,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            VisitResult::construct(ret, rt::ok!(TypeOracle::get_const_string_type()), {
                constexpr_string(t_4.p(), {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str_move(t_3.p(), c"\"".as_ptr(), {
                                <basic_string<i8>>::substr(
                                    t.p(),
                                    &raw const (*expr).literal,
                                    1,
                                    <basic_string<i8>>::size(&raw const (*expr).literal).wrapping_sub(2),
                                );
                                t.live()
                            });
                            t_3.live()
                        },
                        c"\"".as_ptr(),
                    );
                    t_2.live()
                });
                t_4.live()
            });
        }
    }

    pub unsafe fn get_builtin_code(ret: *mut VisitResult, this: *mut Self, builtin: *mut Builtin) {
        if Callable::is_external(builtin as *const Callable) || !matches!(Builtin::kind(builtin), BuiltinKind::Stub) {
            {
                report_error::<*const [i8; 83], *const [i8; 83]>(rt::literal(
                    b"creating function pointers is only allowed for internal builtins with stub linkage\0",
                ));
                return rt::nothing();
            };
        }
        let type_: *const Type = {
            rt::temp!(t, VectorTypePtrAllocator);
            rt::ok!(TypeOracle::get_builtin_pointer_type(
                {
                    VectorTypePtrAllocator::construct_copy_2(
                        t.p(),
                        &raw const (*Callable::signature(builtin as *const Callable)).parameter_types.types,
                    );
                    t.live()
                },
                (*Callable::signature(builtin as *const Callable)).return_type
            )) as *const Type
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, PushBuiltinPointerInstruction);
            rt::temp!(t_3, Instruction);
            rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                *t_3.p() = Instruction::new_2::<PushBuiltinPointerInstruction>({
                    PushBuiltinPointerInstruction::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_copy(
                                t.p(),
                                Callable::external_name(builtin as *const Callable),
                            );
                            t.live()
                        },
                        type_,
                    );
                    t_2.live()
                });
                t_3.live()
            }));
        }
        VisitResult::construct_with_stack_range(ret, type_, CfgAssembler::top_range(Self::assembler(this), 1));
    }

    pub unsafe fn visit_location_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut LocationExpression) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        {
            rt::temp!(t, LocationReference);
            rt::temp!(t_2, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                rt::ok!(Self::generate_fetch_from_location(t_2.p(), this, {
                    rt::ok!(Self::get_location_reference(t.p(), this, expr as *mut Expression));
                    t.live()
                }));
                t_2.live()
            }));
        }
    }

    pub unsafe fn visit_field_access_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut FieldAccessExpression,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        rt::local!(location, LocationReference);
        rt::ok!(Self::get_location_reference_field_access_expression(location, this, expr));
        let _location = rt::guard(location);
        if LocationReference::is_bit_field_access(location) {
            let identifier: *mut IdentifierExpression =
                IdentifierExpression::dynamic_cast((*expr).object as *mut AstNode);
            if !identifier.is_null() {
                *UnorderedMapIdentifier::index_move_expression(
                    &raw mut (*this).bitfield_expressions,
                    &mut &raw const (*expr).base.base,
                ) = (*identifier).name;
            }
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                rt::ok!(Self::generate_fetch_from_location(t.p(), this, location));
                t.live()
            }));
        }
    }

    pub unsafe fn visit_goto_statement(this: *mut Self, stmt: *mut GotoStatement) -> *const Type {
        let label: *mut Binding<LocalLabel> = rt::ok!(Self::lookup_label(this, &raw const (*(*stmt).label).value));
        let mut parameter_count: usize = VectorTypePtrAllocator::size(&raw const (*label).base.parameter_types);
        if VectorExpressionPtrAllocator_2::size(&raw const (*stmt).arguments) != parameter_count {
            {
                report_error_i8_2::<60, *mut usize, 8, *mut usize, 2, *mut usize, usize>(
                    rt::literal(b"goto to label has incorrect number of parameters (expected \0"),
                    &raw mut parameter_count,
                    rt::literal(b" found \0"),
                    &mut VectorExpressionPtrAllocator_2::size(&raw const (*stmt).arguments),
                    rt::literal(b")\0"),
                );
                return rt::nothing();
            };
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(
                (*(*stmt).label).base.pos,
                Binding::<LocalLabel>::declaration_position(label),
            );
        }
        if GlobalContext::collect_kythe_data() {
            KytheData::add_binding_use_local_label((*(*stmt).label).base.pos, label);
        }
        let mut i: usize = 0;
        let mut arguments: StackRange = CfgAssembler::top_range(Self::assembler(this), 0);
        for e in rt::values(
            VectorExpressionPtrAllocator_2::begin(&raw mut (*stmt).arguments).__i,
            VectorExpressionPtrAllocator_2::end(&raw mut (*stmt).arguments).__i,
        ) {
            rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
            rt::local!(result, VisitResult);
            rt::ok!(Self::visit_expression(result, this, e));
            let _result = rt::guard(result);
            let parameter_type = *VectorTypePtrAllocator::index(&raw mut (*label).base.parameter_types, i);
            i = i.wrapping_add(1);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                VisitResult::assign_move(result, {
                    rt::ok!(Self::generate_implicit_convert(t_2.p(), this, parameter_type, {
                        VisitResult::construct_copy(t.p(), result);
                        t.live()
                    }));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                StackRange::extend(
                    &raw mut arguments,
                    *VisitResult::stack_range({
                        rt::ok!(ImplementationVisitorStackScope::yield_(t_2.p(), &raw mut scope, {
                            VisitResult::construct_copy(t.p(), result);
                            t.live()
                        }));
                        t_2.live()
                    }),
                );
            }
        }
        rt::ok!(CfgAssembler::goto_with_preserved_slots(Self::assembler(this), (*label).base.block, arguments.size()));
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_if_statement(this: *mut Self, stmt: *mut IfStatement) -> *const Type {
        let has_else: bool = (*stmt).if_false.base.base.base.base.base.has_value();
        if (*stmt).is_constexpr {
            rt::local!(expression_result, VisitResult);
            rt::ok!(Self::visit_expression(expression_result, this, (*stmt).condition));
            let _expression_result = rt::guard(expression_result);
            if VisitResult::type_(expression_result) != rt::ok!(TypeOracle::get_constexpr_bool_type()) {
                rt::local!(stream, basic_stringstream);
                basic_stringstream::construct(stream);
                let _stream = rt::guard(stream);
                rt::ok!(print_type(
                    print_str(
                        print_str(
                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"expression should return type constexpr bool ".as_ptr()
                        ),
                        c"but returns type ".as_ptr()
                    ),
                    VisitResult::type_(expression_result)
                ));
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), stream);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            let true_block: *mut Block = CfgAssembler::new_block(
                Self::assembler(this),
                &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                false,
            );
            let false_block: *mut Block = CfgAssembler::new_block(
                Self::assembler(this),
                &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                false,
            );
            let mut done_block: *mut Block = CfgAssembler::new_block(
                Self::assembler(this),
                &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                false,
            );
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, ConstexprBranchInstruction);
                rt::temp!(t_3, Instruction);
                rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                    *t_3.p() = Instruction::new_2::<ConstexprBranchInstruction>({
                        ConstexprBranchInstruction::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_copy(
                                    t.p(),
                                    VisitResult::constexpr_value(expression_result),
                                );
                                t.live()
                            },
                            true_block,
                            false_block,
                        );
                        t_2.live()
                    });
                    t_3.live()
                }));
            }
            CfgAssembler::bind(Self::assembler(this), true_block);
            let left_result: *const Type = rt::ok!(Self::visit_statement(this, (*stmt).if_true));
            if left_result == rt::ok!(TypeOracle::get_void_type()) {
                rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
            }
            CfgAssembler::bind(Self::assembler(this), false_block);
            let mut right_result: *const Type = rt::ok!(TypeOracle::get_void_type());
            if has_else {
                right_result = rt::ok!(Self::visit_statement(
                    this,
                    *optional::<*mut Statement>::deref_mut(&raw mut (*stmt).if_false)
                ));
            }
            if right_result == rt::ok!(TypeOracle::get_void_type()) {
                rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
            }
            if Type::is_never(left_result) != Type::is_never(right_result) {
                rt::local!(stream, basic_stringstream);
                basic_stringstream::construct(stream);
                let _stream = rt::guard(stream);
                {
                    rt::temp!(t, basic_string<i8>);
                    print_string(
                        print_str(
                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"either both or neither branches in a constexpr if statement must reach their end at"
                                .as_ptr(),
                        ),
                        {
                            position_as_string(t.p(), (*stmt).base.base.pos);
                            t.live()
                        },
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), stream);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            if left_result != rt::ok!(TypeOracle::get_never_type()) {
                CfgAssembler::bind(Self::assembler(this), done_block);
            }
            left_result
        } else {
            let true_block: *mut Block = {
                rt::temp!(t, OptionalTypePtrStack);
                CfgAssembler::new_block(
                    Self::assembler(this),
                    {
                        OptionalTypePtrStack::construct_from_v_3(
                            t.p(),
                            CfgAssembler::current_stack(Self::assembler(this)),
                        );
                        t.live()
                    },
                    is_deferred((*stmt).if_true),
                )
            };
            let false_block: *mut Block = {
                rt::temp!(t, OptionalTypePtrStack);
                CfgAssembler::new_block(
                    Self::assembler(this),
                    {
                        OptionalTypePtrStack::construct_from_v_3(
                            t.p(),
                            CfgAssembler::current_stack(Self::assembler(this)),
                        );
                        t.live()
                    },
                    (*stmt).if_false.to_bool()
                        && is_deferred(*optional::<*mut Statement>::deref_mut(&raw mut (*stmt).if_false)),
                )
            };
            rt::ok!(Self::generate_expression_branch(this, (*stmt).condition, true_block, false_block));
            let mut live = false;
            let done_block: *mut Block;
            if has_else {
                done_block = CfgAssembler::new_block(
                    Self::assembler(this),
                    &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                    false,
                );
            } else {
                done_block = false_block;
                live = true;
            }
            CfgAssembler::bind(Self::assembler(this), true_block);
            let result: *const Type = rt::ok!(Self::visit_statement(this, (*stmt).if_true));
            if result == rt::ok!(TypeOracle::get_void_type()) {
                live = true;
                rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
            }
            if has_else {
                CfgAssembler::bind(Self::assembler(this), false_block);
                let result: *const Type = rt::ok!(Self::visit_statement(
                    this,
                    *optional::<*mut Statement>::deref_mut(&raw mut (*stmt).if_false)
                ));
                if result == rt::ok!(TypeOracle::get_void_type()) {
                    live = true;
                    rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
                }
            }
            if live {
                CfgAssembler::bind(Self::assembler(this), done_block);
            }
            if live { rt::ok!(TypeOracle::get_void_type()) } else { rt::ok!(TypeOracle::get_never_type()) }
        }
    }

    pub unsafe fn visit_while_statement(this: *mut Self, stmt: *mut WhileStatement) -> *const Type {
        let body_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                false,
            )
        };
        let exit_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                false,
            )
        };
        let header_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        rt::ok!(CfgAssembler::goto(Self::assembler(this), header_block));
        CfgAssembler::bind(Self::assembler(this), header_block);
        rt::ok!(Self::generate_expression_branch(this, (*stmt).condition, body_block, exit_block));
        CfgAssembler::bind(Self::assembler(this), body_block);
        {
            rt::local!(activator, BreakContinueActivator);
            BreakContinueActivator::construct(activator, exit_block, header_block);
            let _activator = rt::guard(activator);
            let body_result: *const Type = rt::ok!(Self::visit_statement(this, (*stmt).body));
            if body_result != rt::ok!(TypeOracle::get_never_type()) {
                rt::ok!(CfgAssembler::goto(Self::assembler(this), header_block));
            }
        }
        CfgAssembler::bind(Self::assembler(this), exit_block);
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_block_statement(this: *mut Self, block: *mut BlockStatement) -> *const Type {
        rt::scoped!(
            BlockBindings<LocalValue>,
            block_bindings = BlockBindings::<LocalValue>::new(ContextualVariableValueBindingsManager::get())
        );
        let mut type_: *const Type = rt::ok!(TypeOracle::get_void_type());
        for s in rt::values(
            VectorStatementPtrAllocator_2::begin(&raw mut (*block).statements).__i,
            VectorStatementPtrAllocator_2::end(&raw mut (*block).statements).__i,
        ) {
            rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                source_position,
                &raw mut (*s).base.pos,
            );
            let _source_position = rt::guard(source_position);
            if Type::is_never(type_) {
                {
                    report_error::<*const [i8; 40], *const [i8; 40]>(rt::literal(
                        b"statement after non-returning statement\0",
                    ));
                    return rt::nothing();
                };
            }
            let var_declaration: *mut VarDeclarationStatement =
                VarDeclarationStatement::dynamic_cast(s as *mut AstNode);
            if !var_declaration.is_null() {
                type_ = rt::ok!(Self::visit_var_declaration_statement_with_block_bindings(
                    this,
                    var_declaration,
                    &raw mut block_bindings
                ));
            } else {
                type_ = rt::ok!(Self::visit_statement(this, s));
            }
        }
        type_
    }

    pub unsafe fn visit_debug_statement(this: *mut Self, stmt: *mut DebugStatement) -> *const Type {
        rt::local!(reason, basic_string<i8>);
        <basic_string<i8>>::construct(reason);
        let _reason = rt::guard(reason);
        let mut kind = AbortInstructionKind::DebugBreak;
        let return_type: *const Type;
        match (*stmt).kind {
            DebugStatementKind::Unreachable => {
                // Use the same string as in C++ to simplify fuzzer pattern-matching.
                <basic_string<i8>>::assign_str_2(reason, *UNREACHABLE_CODE_MESSAGE.p());
                return_type = rt::ok!(TypeOracle::get_never_type());
                kind = AbortInstructionKind::Unreachable;
            }
            DebugStatementKind::Debug => {
                <basic_string<i8>>::assign_str_2(reason, c"debug break".as_ptr());
                return_type = rt::ok!(TypeOracle::get_void_type());
                kind = AbortInstructionKind::DebugBreak;
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, AbortInstruction);
            rt::temp!(t_3, Instruction);
            rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                *t_3.p() = Instruction::new_2::<AbortInstruction>({
                    AbortInstruction::construct(t_2.p(), kind, {
                        <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                });
                t_3.live()
            }));
        }
        return_type
    }
}

pub unsafe fn format_assert_source(ret: *mut basic_string<i8>, str_: *const basic_string<i8>) {
    // Replace all whitespace characters with a space character.
    rt::local!(str_no_newlines, basic_string<i8>);
    <basic_string<i8>>::construct_copy(str_no_newlines, str_);
    let _str_no_newlines = rt::guard(str_no_newlines);
    replace_if(
        <basic_string<i8>>::begin(str_no_newlines),
        <basic_string<i8>>::end(str_no_newlines),
        FormatAssertSourceClosure_2 { _empty: 0 },
        &(b' ' as i8),
    );
    // str might include indentation, squash multiple space characters into one.
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    unique_copy(
        <basic_string<i8>>::begin(str_no_newlines),
        <basic_string<i8>>::end(str_no_newlines),
        back_inserter::<basic_string<i8>>(ret),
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
    pub unsafe fn call(this: *const Self, c: u8) -> i32 { isspace(c as i32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatAssertSourceClosure {
    pub _empty: u8,
}

impl FormatAssertSourceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i8, b: i8) -> bool { a as u8 == b' ' && b as u8 == b' ' }
}

impl ImplementationVisitor {
    pub unsafe fn visit_assert_statement(this: *mut Self, stmt: *mut AssertStatement) -> *const Type {
        if matches!((*stmt).kind, AssertKind::StaticAssert) {
            let mut message = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_move(
                    &raw mut message,
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"static_assert(".as_ptr(), &raw const (*stmt).source);
                                t.live()
                            },
                            c") at ".as_ptr(),
                        );
                        t_2.live()
                    },
                    {
                        to_string_source_position(t_3.p(), &raw mut (*stmt).base.base.pos);
                        t_3.live()
                    },
                );
            }
            let _message = rt::guard(&raw mut message);
            {
                rt::temp!(t, [basic_string<i8>; 2]);
                rt::temp!(t_2, VectorStringAllocator);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_5, QualifiedName);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, [VisitResult; 2]);
                rt::temp!(t_9, Arguments);
                rt::temp!(t_10, VectorTypePtrAllocator);
                rt::temp!(t_4, VisitResult);
                rt::ok!(Self::generate_call_qualified_name(
                    t_4.p(),
                    this,
                    {
                        QualifiedName::construct_with_namespace_qualification(
                            t_5.p(),
                            {
                                VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                    t_2.p(),
                                    initializer_list::<basic_string<i8>> {
                                        __begin: {
                                            {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    rt::EMPTY.as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );

                                                <basic_string<i8>>::construct_with_s(
                                                    a.add(1),
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                            }
                                            t.live()
                                        } as *const basic_string<i8>,
                                        __size: 2,
                                    },
                                );
                                t_2.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    *STATIC_ASSERT_MACRO_STRING.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                        );
                        t_5.live()
                    },
                    {
                        {
                            let v = t_9.p();
                            VisitResultVector::construct(
                                &raw mut (*v).parameters,
                                initializer_list::<VisitResult> {
                                    __begin: {
                                        {
                                            let a = t_8.p() as *mut VisitResult;
                                            rt::ok!(Self::visit_expression(a, this, (*stmt).expression));
                                            let _part = rt::part(a);
                                            VisitResult::construct(
                                                a.add(1),
                                                rt::ok!(TypeOracle::get_constexpr_string_type()),
                                                {
                                                    constexpr_string(t_7.p(), {
                                                        string_literal_quote(t_6.p(), &raw const message);
                                                        t_6.live()
                                                    });
                                                    t_7.live()
                                                },
                                            );
                                        }
                                        t_8.live()
                                    } as *const VisitResult,
                                    __size: 2,
                                },
                            );

                            (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                        }
                        t_9.live()
                    },
                    {
                        *t_10.p() = VectorTypePtrAllocator::new();
                        t_10.live()
                    },
                    false
                ));
                t_4.live();
            }
            return rt::ok!(TypeOracle::get_void_type());
        }
        // When the sandbox is off, sbxchecks become dchecks.
        let do_check = !matches!((*stmt).kind, AssertKind::Dcheck) || GlobalContext::force_assert_statements();
        let mut resume_block = std::ptr::null_mut::<Block>();
        if !do_check {
            let unreachable_block: *mut Block = {
                rt::temp!(t, OptionalTypePtrStack);
                CfgAssembler::new_block(
                    Self::assembler(this),
                    {
                        OptionalTypePtrStack::construct_from_v_3(
                            t.p(),
                            CfgAssembler::current_stack(Self::assembler(this)),
                        );
                        t.live()
                    },
                    false,
                )
            };
            {
                rt::temp!(t, OptionalTypePtrStack);
                resume_block = CfgAssembler::new_block(
                    Self::assembler(this),
                    {
                        OptionalTypePtrStack::construct_from_v_3(
                            t.p(),
                            CfgAssembler::current_stack(Self::assembler(this)),
                        );
                        t.live()
                    },
                    false,
                );
            }
            rt::ok!(CfgAssembler::goto(Self::assembler(this), resume_block));
            CfgAssembler::bind(Self::assembler(this), unreachable_block);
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
        let true_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                false,
            )
        };
        let false_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                true,
            )
        };
        rt::ok!(Self::generate_expression_branch(this, (*stmt).expression, true_block, false_block));
        CfgAssembler::bind(Self::assembler(this), false_block);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, AbortInstruction);
            rt::temp!(t_5, Instruction);
            rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                *t_5.p() = Instruction::new_2::<AbortInstruction>({
                    AbortInstruction::construct(t_4.p(), AbortInstructionKind::AssertionFailure, {
                        add_move_str(
                            t_3.p(),
                            {
                                add_str_move(t_2.p(), c"Torque assert '".as_ptr(), {
                                    format_assert_source(t.p(), &raw const (*stmt).source);
                                    t.live()
                                });
                                t_2.live()
                            },
                            c"' failed".as_ptr(),
                        );
                        t_3.live()
                    });
                    t_4.live()
                });
                t_5.live()
            }));
        }
        CfgAssembler::bind(Self::assembler(this), true_block);
        if !do_check {
            CfgAssembler::bind(Self::assembler(this), resume_block);
        }
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_expression_statement(this: *mut Self, stmt: *mut ExpressionStatement) -> *const Type {
        let type_: *const Type = {
            rt::temp!(t, VisitResult);
            VisitResult::type_({
                rt::ok!(Self::visit_expression(t.p(), this, (*stmt).expression));
                t.live()
            })
        };
        if Type::is_never(type_) { type_ } else { rt::ok!(TypeOracle::get_void_type()) }
    }

    pub unsafe fn visit_return_statement(this: *mut Self, stmt: *mut ReturnStatement) -> *const Type {
        let current_callable = *ContextualVariable::<CurrentCallable, *mut Callable>::get();
        if Type::is_never((*Callable::signature(current_callable)).return_type) {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            print_str(
                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"cannot return from a function with return type never".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let end: *mut LocalLabel = {
            rt::temp!(t, basic_string<i8>);
            (if Declarable::is_macro(current_callable as *const Declarable) {
                rt::ok!(Self::lookup_label(this, {
                    <basic_string<i8>>::construct_with_s(t.p(), *MACRO_END_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                    t.live()
                }))
            } else {
                std::ptr::null_mut::<Binding<LocalLabel>>()
            }) as *mut LocalLabel
        };
        if Callable::has_return_value(current_callable) {
            if !(*stmt).value.to_bool() {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                rt::ok!(print_type(
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"return expression needs to be specified for a return type of ".as_ptr()
                    ),
                    (*Callable::signature(current_callable)).return_type
                ));
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), s);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::local!(expression_result, VisitResult);
            rt::ok!(Self::visit_expression(
                expression_result,
                this,
                *optional::<*mut Expression>::deref_mut(&raw mut (*stmt).value)
            ));
            let _expression_result = rt::guard(expression_result);
            rt::local!(return_result, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(Self::generate_implicit_convert(
                    return_result,
                    this,
                    (*Callable::signature(current_callable)).return_type,
                    {
                        VisitResult::construct_copy(t.p(), expression_result);
                        t.live()
                    }
                ));
            }
            let _return_result = rt::guard(return_result);
            if Declarable::is_macro(current_callable as *const Declarable) {
                if VisitResult::is_on_stack(return_result) {
                    let return_value_range: StackRange = rt::ok!(Self::generate_label_goto(
                        this,
                        end,
                        optional::<StackRange>::from_v_2(*VisitResult::stack_range(return_result))
                    ));
                    {
                        rt::temp!(t, VisitResult);
                        Self::set_return_value(this, {
                            VisitResult::construct_with_stack_range(
                                t.p(),
                                VisitResult::type_(return_result),
                                return_value_range,
                            );
                            t.live()
                        });
                    }
                } else {
                    rt::ok!(Self::generate_label_goto(this, end, optional::<StackRange>::new()));
                    {
                        rt::temp!(t, VisitResult);
                        Self::set_return_value(this, {
                            VisitResult::construct_copy(t.p(), return_result);
                            t.live()
                        });
                    }
                }
            } else if Declarable::is_builtin(current_callable as *const Declarable) {
                rt::ok!(CfgAssembler::emit(
                    Self::assembler(this),
                    &mut rt::scoped(Instruction::new::<ReturnInstruction>(
                        &mut rt::scoped(ReturnInstruction::new(rt::ok!(lowered_slot_count(
                            (*Callable::signature(current_callable)).return_type
                        ))))
                        .0
                    ))
                    .0
                ));
            } else {
                unreachable!();
            }
        } else {
            if (*stmt).value.to_bool() {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                print_str(
                    (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"return expression can't be specified for a void or never return type".as_ptr(),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), s);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            rt::ok!(Self::generate_label_goto(this, end, optional::<StackRange>::new()));
        }
        Callable::increment_returns(current_callable);
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_try_label_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut TryLabelExpression) {
        let parameter_count: usize = VectorIdentifier_2::size(&raw const (*(*expr).label_block).parameters.names);
        rt::scoped!(VectorVisitResult, parameters = VectorVisitResult::new());
        let done_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        *ret = VisitResult::new();
        let _try_result = rt::guard(ret);
        let label_block: *mut Block;
        {
            rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                source_position,
                &raw mut (*(*expr).label_block).base.pos,
            );
            let _source_position = rt::guard(source_position);
            if (*(*expr).label_block).parameters.has_varargs {
                {
                    report_error::<*const [i8; 36], *const [i8; 36]>(rt::literal(
                        b"cannot use ... for label parameters\0",
                    ));
                    return rt::nothing();
                };
            }
            rt::local!(label_input_stack, Stack<*const Type>);
            Stack::<*const Type>::construct_copy(label_input_stack, CfgAssembler::current_stack(Self::assembler(this)));
            let _label_input_stack = rt::guard(label_input_stack);
            rt::scoped!(VectorTypePtrAllocator, parameter_types = VectorTypePtrAllocator::new());
            for i in 0..parameter_count {
                let type_: *const Type = rt::ok!(TypeVisitor::compute_type(*VectorTypeExpression::index(
                    &raw mut (*(*expr).label_block).parameters.types,
                    i
                )));
                VectorTypePtrAllocator::push_back_4(&raw mut parameter_types, type_);
                if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
                    {
                        report_error::<*const [i8; 46], *const [i8; 46]>(rt::literal(
                            b"no constexpr type allowed for label arguments\0",
                        ));
                        return rt::nothing();
                    };
                }
                let range: StackRange = {
                    rt::temp!(t, VectorTypePtrAllocator);
                    Stack::<*const Type>::push_many(label_input_stack, {
                        rt::ok!(lower_type(t.p(), type_));
                        t.live()
                    })
                };
                {
                    rt::temp!(t, VisitResult);
                    VectorVisitResult::push_back_move_move_10(&raw mut parameters, {
                        VisitResult::construct_with_stack_range(t.p(), type_, range);
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, OptionalTypePtrStack);
                label_block = CfgAssembler::new_block(
                    Self::assembler(this),
                    {
                        OptionalTypePtrStack::construct_from_v_ref(t.p(), label_input_stack);
                        t.live()
                    },
                    is_deferred((*(*expr).label_block).body),
                );
            }
            rt::local!(label_binding, Binding<LocalLabel>);
            Binding::<LocalLabel>::construct_identifier(
                label_binding,
                ContextualVariableLabelBindingsManager::get(),
                (*(*expr).label_block).label,
                &mut rt::scoped(LocalLabel::new(
                    label_block,
                    &mut rt::scoped(VectorTypePtrAllocator::new_move(&raw mut parameter_types)).0,
                ))
                .0,
            );
            let _label_binding = rt::guard(label_binding);
            // Visit try
            rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(this));
            {
                rt::temp!(t, VisitResult);
                VisitResult::assign_move(ret, {
                    rt::ok!(Self::visit_expression(t.p(), this, (*expr).try_expression));
                    t.live()
                });
            }
            if VisitResult::type_(ret) != rt::ok!(TypeOracle::get_never_type()) {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    VisitResult::assign_move(ret, {
                        rt::ok!(ImplementationVisitorStackScope::yield_(t_2.p(), &raw mut stack_scope, {
                            VisitResult::construct_copy(t.p(), ret);
                            t.live()
                        }));
                        t_2.live()
                    });
                }
                rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
            }
        }
        // Visit and output the code for the label block. If the label block falls
        // through, then the try must not return a value. Also, if the try doesn't
        // fall through, but the label does, then overall the try-label block
        // returns type void.
        CfgAssembler::bind(Self::assembler(this), label_block);
        let label_result: *const Type = {
            rt::scoped!(
                BlockBindings<LocalValue>,
                parameter_bindings = BlockBindings::<LocalValue>::new(ContextualVariableValueBindingsManager::get())
            );
            for i in 0..parameter_count {
                let name = *VectorIdentifier_2::index(&raw mut (*(*expr).label_block).parameters.names, i);
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, LocationReference);
                    rt::temp!(t_4, LocalValue);
                    rt::ok!(BlockBindings::<LocalValue>::add_identifier(
                        &raw mut parameter_bindings,
                        name,
                        {
                            LocalValue::construct(t_4.p(), {
                                LocationReference::temporary_with_temporary(
                                    t_3.p(),
                                    {
                                        VisitResult::construct_copy(
                                            t.p(),
                                            VectorVisitResult::index(&raw mut parameters, i),
                                        );
                                        t.live()
                                    },
                                    {
                                        add_str(t_2.p(), c"parameter ".as_ptr(), &raw const (*name).value);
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
            rt::ok!(Self::visit_statement(this, (*(*expr).label_block).body))
        };
        if !Type::is_void_or_never(VisitResult::type_(ret)) && Type::is_void(label_result) {
            {
                report_error::<*const [i8; 63], *const [i8; 63]>(rt::literal(
                    b"otherwise clauses cannot fall through in a non-void expression\0",
                ));
                return rt::nothing();
            };
        }
        if label_result != rt::ok!(TypeOracle::get_never_type()) {
            rt::ok!(CfgAssembler::goto(Self::assembler(this), done_block));
        }
        if Type::is_void(label_result) && Type::is_never(VisitResult::type_(ret)) {
            {
                rt::temp!(t, VisitResult);
                VisitResult::assign_move(ret, {
                    VisitResult::construct_with_stack_range(
                        t.p(),
                        rt::ok!(TypeOracle::get_void_type()),
                        *VisitResult::stack_range(ret),
                    );
                    t.live()
                });
            }
        }
        if !Type::is_never(VisitResult::type_(ret)) {
            CfgAssembler::bind(Self::assembler(this), done_block);
        }
        core::mem::forget(_try_result);
    }

    pub unsafe fn visit_statement_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut StatementExpression) {
        VisitResult::construct_with_stack_range(
            ret,
            rt::ok!(Self::visit_statement(this, (*expr).statement)),
            CfgAssembler::top_range(Self::assembler(this), 0),
        );
    }

    pub unsafe fn visit_initializer_results(
        ret: *mut InitializerResults,
        this: *mut Self,
        class_type: *const ClassType,
        initializers: *const VectorNameAndExpression,
    ) {
        InitializerResults::construct(ret);
        let _result = rt::guard(ret);
        for initializer in rt::each(
            VectorNameAndExpression::begin_const(initializers).__i,
            VectorNameAndExpression::end_const(initializers).__i,
        ) {
            VectorIdentifier_2::push_back_4(&raw mut (*ret).names, (*initializer).name);
            let mut e = (*initializer).expression;
            let field: *const Field = rt::ok!(AggregateType::lookup_field(
                class_type as *const AggregateType,
                &raw const (*(*initializer).name).value
            ));
            let has_index: bool =
                OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*field).index.base.base.base.base.base);
            let s: *mut SpreadExpression = SpreadExpression::dynamic_cast(e as *mut AstNode);
            if !s.is_null() {
                if !has_index {
                    {
                        report_error_i8_5::<74, *mut basic_string<i8>, 10, *mut basic_string<i8>>(
                            rt::literal(b"spread expressions can only be used to initialize indexed class fields ('\0"),
                            &raw mut (*(*initializer).name).value,
                            rt::literal(b"' is not)\0"),
                        );
                        return rt::nothing();
                    };
                }
                e = (*s).spreadee;
            } else if has_index {
                {
                    report_error_i8_5::<26, *mut basic_string<i8>, 45, *mut basic_string<i8>>(
                        rt::literal(b"the indexed class field '\0"),
                        &raw mut (*(*initializer).name).value,
                        rt::literal(b"' must be initialized with a spread operator\0"),
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, VisitResult);
                rt::ok!(Self::visit_expression(t.p(), this, e));
                let a = t.live();
                VisitResult::assign_move(
                    MapVisitResult::index_string(
                        &raw mut (*ret).field_value_map,
                        &raw const (*field).name_and_type.name,
                    ),
                    a,
                );
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn generate_field_reference(
        ret: *mut LocationReference,
        this: *mut Self,
        object: *mut VisitResult,
        field: *const Field,
        class_type: *const ClassType,
        treat_optional_as_indexed: bool,
    ) {
        if OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*field).index.base.base.base.base.base) {
            rt::local!(slice, LocationReference);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, [VisitResult; 1]);
                rt::temp!(t_3, Arguments);
                rt::temp!(t_4, VectorTypePtrAllocator);
                rt::temp!(t_5, VisitResult);
                LocationReference::heap_slice_with_heap_slice(slice, {
                    rt::ok!(Self::generate_call(
                        t_5.p(),
                        this,
                        {
                            ClassType::get_slice_macro_name(t.p(), class_type, field);
                            t.live()
                        },
                        {
                            {
                                let v = t_3.p();
                                VisitResultVector::construct(
                                    &raw mut (*v).parameters,
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            let a = t_2.p() as *mut VisitResult;
                                            VisitResult::construct_copy(a, object);
                                            t_2.live()
                                        } as *const VisitResult,
                                        __size: 1,
                                    },
                                );

                                (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                            }
                            t_3.live()
                        },
                        {
                            *t_4.p() = VectorTypePtrAllocator::new();
                            t_4.live()
                        },
                        false
                    ));
                    t_5.live()
                });
            }
            let _slice = rt::guard(slice);
            if (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*field).index)).optional
                && !treat_optional_as_indexed
            {
                // This field was declared using optional syntax, so any reference to it
                // is implicitly a reference to the first item.
                {
                    rt::temp!(t, LocationReference);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, VisitResult);
                    rt::ok!(Self::generate_reference_to_item_in_heap_slice(
                        ret,
                        this,
                        {
                            LocationReference::construct_copy(t.p(), slice);
                            t.live()
                        },
                        {
                            VisitResult::construct(t_3.p(), rt::ok!(TypeOracle::get_const_int31_type()), {
                                <basic_string<i8>>::construct_with_s(
                                    t_2.p(),
                                    c"0".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            });
                            t_3.live()
                        }
                    ));
                }
                return;
            } else {
                LocationReference::construct_move(ret, slice);
                return;
            }
        }
        let mut result_range: StackRange = CfgAssembler::top_range(Self::assembler(this), 0);
        {
            rt::temp!(t, VisitResult);
            StackRange::extend(
                &raw mut result_range,
                *VisitResult::stack_range({
                    rt::ok!(Self::generate_copy(t.p(), this, object));
                    t.live()
                }),
            );
        }
        rt::local!(offset, VisitResult);
        {
            rt::temp!(t, basic_string<i8>);
            VisitResult::construct(offset, rt::ok!(TypeOracle::get_const_int31_type()), {
                utils::to_string_usize(t.p(), optional::<usize>::deref(&raw const (*field).offset));
                t.live()
            });
        }
        let _offset = rt::guard(offset);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            VisitResult::assign_move(offset, {
                rt::ok!(Self::generate_implicit_convert(t_2.p(), this, rt::ok!(TypeOracle::get_int_ptr_type()), {
                    VisitResult::construct_copy(t.p(), offset);
                    t.live()
                }));
                t_2.live()
            });
        }
        StackRange::extend(&raw mut result_range, *VisitResult::stack_range(offset));
        let type_: *const Type =
            rt::ok!(TypeOracle::get_reference_type((*field).name_and_type.type_, (*field).const_qualified));
        {
            rt::temp!(t, VisitResult);
            LocationReference::heap_reference_with_heap_reference(
                ret,
                {
                    VisitResult::construct_with_stack_range(t.p(), type_, result_range);
                    t.live()
                },
                (*field).synchronization,
            );
        }
    }

    /// This is used to generate field references during initialization, where we can
    /// reuse the offsets used for computing the allocation size.
    pub unsafe fn generate_field_reference_for_init(
        ret: *mut LocationReference,
        this: *mut Self,
        object: *mut VisitResult,
        field: *const Field,
        layout: *const LayoutForInitialization,
    ) {
        let mut result_range: StackRange = CfgAssembler::top_range(Self::assembler(this), 0);
        {
            rt::temp!(t, VisitResult);
            StackRange::extend(
                &raw mut result_range,
                *VisitResult::stack_range({
                    rt::ok!(Self::generate_copy(t.p(), this, object));
                    t.live()
                }),
            );
        }
        rt::local!(offset, VisitResult);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(Self::generate_implicit_convert(offset, this, rt::ok!(TypeOracle::get_int_ptr_type()), {
                VisitResult::construct_copy(
                    t.p(),
                    MapVisitResult::at_string_string(
                        &raw const (*layout).offsets,
                        &raw const (*field).name_and_type.name,
                    ),
                );
                t.live()
            }));
        }
        let _offset = rt::guard(offset);
        StackRange::extend(&raw mut result_range, *VisitResult::stack_range(offset));
        if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index) {
            rt::local!(length, VisitResult);
            rt::ok!(Self::generate_copy(
                length,
                this,
                MapVisitResult::at_string_string(
                    &raw const (*layout).array_lengths,
                    &raw const (*field).name_and_type.name
                )
            ));
            let _length = rt::guard(length);
            StackRange::extend(&raw mut result_range, *VisitResult::stack_range(length));
            let slice_type: *const Type = rt::ok!(TypeOracle::get_mutable_slice_type((*field).name_and_type.type_));
            {
                rt::temp!(t, VisitResult);
                LocationReference::heap_slice_with_heap_slice(ret, {
                    VisitResult::construct_with_stack_range(t.p(), slice_type, result_range);
                    t.live()
                });
            }
        } else {
            // Const fields are writable during initialization.
            rt::local!(heap_reference, VisitResult);
            VisitResult::construct_with_stack_range(
                heap_reference,
                rt::ok!(TypeOracle::get_mutable_reference_type((*field).name_and_type.type_)),
                result_range,
            );
            let _heap_reference = rt::guard(heap_reference);
            {
                rt::temp!(t, VisitResult);
                LocationReference::heap_reference_with_heap_reference(
                    ret,
                    {
                        VisitResult::construct_copy(t.p(), heap_reference);
                        t.live()
                    },
                    FieldSynchronization::None,
                );
            }
        }
    }

    pub unsafe fn initialize_class(
        this: *mut Self,
        class_type: *const ClassType,
        allocate_result: *mut VisitResult,
        initializer_results: *const InitializerResults,
        layout: *const LayoutForInitialization,
    ) {
        let super_: *const ClassType = ClassType::get_super_class(class_type);
        if !super_.is_null() {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(Self::initialize_class(
                    this,
                    super_,
                    {
                        VisitResult::construct_copy(t.p(), allocate_result);
                        t.live()
                    },
                    initializer_results,
                    layout
                ));
            }
        }
        let range: *const VectorField = rt::ok!(AggregateType::fields(class_type as *const AggregateType));
        for f in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
            // Support optional padding fields.
            if Type::is_void((*f).name_and_type.type_) {
                continue;
            }
            rt::local!(initializer_value, VisitResult);
            VisitResult::construct_copy(
                initializer_value,
                MapVisitResult::at_string_string(
                    &raw const (*initializer_results).field_value_map,
                    &raw const (*f).name_and_type.name,
                ),
            );
            let _initializer_value = rt::guard(initializer_value);
            rt::local!(field, LocationReference);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(Self::generate_field_reference_for_init(
                    field,
                    this,
                    {
                        VisitResult::construct_copy(t.p(), allocate_result);
                        t.live()
                    },
                    f,
                    layout
                ));
            }
            let _field = rt::guard(field);
            if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*f).index) {
                rt::local!(slice, VisitResult);
                VisitResult::construct_copy(slice, LocationReference::get_visit_result(field));
                let _slice = rt::guard(slice);
                {
                    rt::temp!(t, [basic_string<i8>; 1]);
                    rt::temp!(t_2, VectorStringAllocator);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_6, [VisitResult; 2]);
                    rt::temp!(t_7, Arguments);
                    rt::temp!(t_8, VectorTypePtrAllocator);
                    rt::temp!(t_3, VisitResult);
                    rt::ok!(Self::generate_call_qualified_name(
                        t_3.p(),
                        this,
                        {
                            QualifiedName::construct_with_namespace_qualification(
                                t_4.p(),
                                {
                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                        t_2.p(),
                                        initializer_list::<basic_string<i8>> {
                                            __begin: {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            }
                                                as *const basic_string<i8>,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"InitializeFieldsFromIterator".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            {
                                let v = t_7.p();
                                VisitResultVector::construct(
                                    &raw mut (*v).parameters,
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            {
                                                let a = t_6.p() as *mut VisitResult;
                                                VisitResult::construct_copy(a, slice);

                                                VisitResult::construct_copy(a.add(1), initializer_value);
                                            }
                                            t_6.live()
                                        } as *const VisitResult,
                                        __size: 2,
                                    },
                                );

                                (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                            }
                            t_7.live()
                        },
                        {
                            *t_8.p() = VectorTypePtrAllocator::new();
                            t_8.live()
                        },
                        false
                    ));
                    t_3.live();
                }
            } else {
                rt::ok!(Self::generate_assign_to_location(this, field, initializer_value));
            }
        }
    }

    pub unsafe fn generate_array_length_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        array_length: *mut Expression,
        nspace: *mut Namespace,
        bindings: *const MapLocalValue,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(this));
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            pos_scope,
            &raw mut (*array_length).base.pos,
        );
        let _pos_scope = rt::guard(pos_scope);
        // Switch to the namespace where the class was declared.
        rt::local!(current_scope_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(current_scope_scope, nspace);
        let _current_scope_scope = rt::guard(current_scope_scope);
        // Reset local bindings and install local binding for the preceding fields.
        rt::local!(bindings_managers_scope, BindingsManagersScope);
        BindingsManagersScope::construct(bindings_managers_scope);
        let _bindings_managers_scope = rt::guard(bindings_managers_scope);
        rt::scoped!(
            BlockBindings<LocalValue>,
            field_bindings = BlockBindings::<LocalValue>::new(ContextualVariableValueBindingsManager::get())
        );
        let mut begin: __map_const_iterator<TreeConstIteratorStringValueTypeLocalValue> =
            MapLocalValue::begin_const(bindings);
        let end: __map_const_iterator<TreeConstIteratorStringValueTypeLocalValue> = MapLocalValue::end_const(bindings);
        while map::ne_tree_const_iterator::<
            basic_string<i8>,
            LocalValue,
            __tree_node<ValueTypeLocalValue, PairStringBasicStringConstLocalValue>,
        >(begin, end)
        {
            let p: *const PairStringBasicStringConstLocalValue =
                __map_const_iterator::<TreeConstIteratorStringValueTypeLocalValue>::deref(&raw const begin);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, LocalValue);
                rt::ok!(BlockBindings::<LocalValue>::add(
                    &raw mut field_bindings,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), &raw const (*p).first);
                        t.live()
                    },
                    {
                        LocalValue::construct_copy(t_2.p(), &raw const (*p).second);
                        t_2.live()
                    },
                    true
                ));
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeLocalValue>::inc(&raw mut begin);
        }
        rt::local!(length, VisitResult);
        rt::ok!(Self::visit_expression(length, this, array_length));
        let _length = rt::guard(length);
        let mut converted_length = rt::room!(VisitResult);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, [VisitResult; 1]);
            rt::temp!(t_3, Arguments);
            let mut t_4 = rt::room!([*const Type; 2]);
            rt::temp!(t_5, VectorTypePtrAllocator);
            rt::ok!(Self::generate_call(
                &raw mut converted_length,
                this,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Convert".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    {
                        let v = t_3.p();
                        VisitResultVector::construct(
                            &raw mut (*v).parameters,
                            initializer_list::<VisitResult> {
                                __begin: {
                                    let a = t_2.p() as *mut VisitResult;
                                    VisitResult::construct_copy(a, length);
                                    t_2.live()
                                } as *const VisitResult,
                                __size: 1,
                            },
                        );

                        (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                    }
                    t_3.live()
                },
                {
                    VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_5.p(),
                        initializer_list::<*const Type> {
                            __begin: {
                                t_4 = [rt::ok!(TypeOracle::get_int_ptr_type()), VisitResult::type_(length)];
                                &raw const t_4
                            } as *const *const Type,
                            __size: 2,
                        },
                    );
                    t_5.live()
                },
                false
            ));
        }
        let _converted_length = rt::guard(&raw mut converted_length);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut stack_scope, {
                VisitResult::construct_copy(t.p(), &raw const converted_length);
                t.live()
            }));
        }
    }

    pub unsafe fn generate_array_length(
        ret: *mut VisitResult,
        this: *mut Self,
        object: *mut VisitResult,
        field: *const Field,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(this));
        let class_type =
            *optional::<*const ClassType>::deref_mut_3(&mut Type::class_supertype(VisitResult::type_(object)));
        rt::local!(bindings, MapLocalValue);
        MapLocalValue::construct(bindings);
        let _bindings = rt::guard(bindings);
        let mut before_current = true;
        {
            rt::local!(range, VectorField);
            rt::ok!(ClassType::compute_all_fields(range, class_type));
            let _range = rt::guard(range);
            for f in rt::each(VectorField::begin(range).__i, VectorField::end(range).__i) {
                if eq(&raw const (*field).name_and_type.name, &raw const (*f).name_and_type.name) {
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_2, LocalValue);
                    rt::temp!(t_6, PairStringBasicStringConstLocalValue);
                    MapLocalValue::insert_string_2::<UniquePtrStringValueTypeTreeNodeLocalValue>(bindings, {
                        PairStringBasicStringConstLocalValue::construct_with_u1_local_value(
                            t_6.p(),
                            &raw const (*f).name_and_type.name,
                            {
                                if (*f).const_qualified {
                                    if before_current {
                                        LocalValue::construct_from_fn(t_2.p(), {
                                            <function<*mut LocationReference>>::construct_2::<
                                                *mut GenerateArrayLengthClosure,
                                                GenerateArrayLengthClosure,
                                            >(t_3.p(), {
                                                {
                                                    let v = t.p();
                                                    (*v).this_ = this;
                                                    VisitResult::construct_copy(&raw mut (*v).object, object);

                                                    Field::construct_copy(&raw mut (*v).f, f);
                                                    (*v).class_type = class_type;
                                                }
                                                t.live()
                                            });
                                            t_3.live()
                                        });
                                    } else {
                                        LocalValue::construct_from_string(t_2.p(), {
                                            <basic_string<i8>>::construct_with_s(
                                                t_4.p(),
                                                c"Array lengths may only refer to fields defined earlier".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_4.live()
                                        });
                                    }
                                } else {
                                    LocalValue::construct_from_string(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(
                                            t_5.p(),
                                            c"Non-const fields cannot be used for array lengths.".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_5.live()
                                    });
                                }
                                t_2.live()
                            },
                        );
                        t_6.live()
                    });
                }
            }
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut stack_scope, {
                rt::ok!(Self::generate_array_length_expression(
                    t.p(),
                    this,
                    (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*field).index)).expr,
                    AggregateType::nspace(class_type as *const AggregateType),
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
    pub this_: *mut ImplementationVisitor,
    pub object: VisitResult,
    pub f: Field,
    pub class_type: *const ClassType,
}

impl GenerateArrayLengthClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).this_ = (*p1).this_;
        VisitResult::construct_copy(&raw mut (*this).object, &raw const (*p1).object);
        Field::construct_copy(&raw mut (*this).f, &raw const (*p1).f);
        (*this).class_type = (*p1).class_type;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).this_ = (*p1).this_;
        VisitResult::construct_move(&raw mut (*this).object, &raw mut (*p1).object);
        Field::construct_copy(&raw mut (*this).f, &raw const (*p1).f);
        (*this).class_type = (*p1).class_type;
    }

    #[inline]
    pub unsafe fn call(ret: *mut LocationReference, this: *const Self) {
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitor::generate_field_reference(
                ret,
                (*this).this_,
                {
                    VisitResult::construct_copy(t.p(), &raw const (*this).object);
                    t.live()
                },
                &raw const (*this).f,
                (*this).class_type,
                false
            ));
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Field::destroy(&raw mut (*this).f);
        VisitResult::destroy(&raw mut (*this).object);
    }
}

impl rt::Destroy for GenerateArrayLengthClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenerateArrayLengthClosure) { GenerateArrayLengthClosure::destroy(this) }
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, p1: *const Self);
}

impl ConstructCopy for GenerateArrayLengthClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { GenerateArrayLengthClosure::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for GenerateArrayLengthClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GenerateArrayLengthClosure::destroy(this) }
}

pub static GENERATE_ARRAY_LENGTH_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(
    c"ZN2v88internal6torque21ImplementationVisitor19GenerateArrayLengthENS1_11VisitResultERKNS1_5FieldEE3$_0",
));

impl ImplementationVisitor {
    pub unsafe fn generate_array_length_class_type(
        ret: *mut VisitResult,
        this: *mut Self,
        class_type: *const ClassType,
        initializer_results: *const InitializerResults,
        field: *const Field,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(this));
        rt::local!(bindings, MapLocalValue);
        MapLocalValue::construct(bindings);
        let _bindings = rt::guard(bindings);
        {
            rt::local!(range, VectorField);
            rt::ok!(ClassType::compute_all_fields(range, class_type));
            let _range = rt::guard(range);
            for f in rt::each(VectorField::begin(range).__i, VectorField::end(range).__i) {
                if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*f).index) {
                    break;
                }
                let fieldname = &raw const (*f).name_and_type.name;
                rt::local!(value, VisitResult);
                VisitResult::construct_copy(
                    value,
                    MapVisitResult::at_string_string(&raw const (*initializer_results).field_value_map, fieldname),
                );
                let _value = rt::guard(value);
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, LocationReference);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_2, LocalValue);
                    rt::temp!(t_6, PairStringBasicStringConstLocalValue);
                    MapLocalValue::insert_string_2::<UniquePtrStringValueTypeTreeNodeLocalValue>(bindings, {
                        PairStringBasicStringConstLocalValue::construct_with_u1_local_value(t_6.p(), fieldname, {
                            if (*f).const_qualified {
                                LocalValue::construct(t_2.p(), {
                                    LocationReference::temporary_with_temporary(
                                        t_3.p(),
                                        {
                                            VisitResult::construct_copy(t.p(), value);
                                            t.live()
                                        },
                                        {
                                            add_str(t_4.p(), c"initial field ".as_ptr(), fieldname);
                                            t_4.live()
                                        },
                                    );
                                    t_3.live()
                                });
                            } else {
                                LocalValue::construct_from_string(t_2.p(), {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"Non-const fields cannot be used for array lengths.".as_ptr(),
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
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut stack_scope, {
                rt::ok!(Self::generate_array_length_expression(
                    t.p(),
                    this,
                    (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*field).index)).expr,
                    AggregateType::nspace(class_type as *const AggregateType),
                    bindings
                ));
                t.live()
            }));
        }
    }

    pub unsafe fn generate_layout_for_initialization(
        ret: *mut LayoutForInitialization,
        this: *mut Self,
        class_type: *const ClassType,
        initializer_results: *const InitializerResults,
    ) {
        LayoutForInitialization::construct(ret);
        let _layout = rt::guard(ret);
        rt::scoped!(VisitResult, offset = VisitResult::new());
        {
            rt::local!(range, VectorField);
            rt::ok!(ClassType::compute_all_fields(range, class_type));
            let _range = rt::guard(range);
            let mut begin: __wrap_iter<*mut Field> = VectorField::begin(range);
            let end: __wrap_iter<*mut Field> = VectorField::end(range);
            while !eq_wrap_iter::<Field>(begin, end) {
                {
                    rt::local!(f, Field);
                    Field::construct_copy(f, begin.deref());
                    let _f = rt::guard(f);
                    if (*f).offset.base.base.base.base.base.has_value() {
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, VisitResult);
                            VisitResult::assign_move(&raw mut offset, {
                                VisitResult::construct(t_2.p(), rt::ok!(TypeOracle::get_const_int31_type()), {
                                    utils::to_string(t.p(), optional::<usize>::deref_mut(&raw mut (*f).offset));
                                    t.live()
                                });
                                t_2.live()
                            });
                        }
                    }
                    VisitResult::assign(
                        MapVisitResult::index_string(&raw mut (*ret).offsets, &raw const (*f).name_and_type.name),
                        &raw const offset,
                    );
                    if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*f).index) {
                        let mut element_size: usize = 0;
                        rt::local!(element_size_string, basic_string<i8>);
                        <basic_string<i8>>::construct(element_size_string);
                        let _element_size_string = rt::guard(element_size_string);
                        {
                            rt::temp!(t, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
                            let a =
                                optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::deref_mut_6({
                                    rt::ok!(size_of_(t.p(), (*f).name_and_type.type_));
                                    t.live()
                                });
                            TupleStringRefUsize::assign_tuple::<basic_string<i8>>(
                                &mut tie::<*mut usize, *mut basic_string<i8>>(
                                    &raw mut element_size,
                                    element_size_string,
                                ),
                                a,
                            );
                        }
                        rt::local!(array_element_size, VisitResult);
                        rt::ok!(cpp_constant(
                            array_element_size,
                            rt::ok!(TypeOracle::get_const_int31_type()),
                            element_size_string
                        ));
                        let _array_element_size = rt::guard(array_element_size);
                        rt::local!(array_length, VisitResult);
                        rt::ok!(Self::generate_array_length_class_type(
                            array_length,
                            this,
                            class_type,
                            initializer_results,
                            f
                        ));
                        let _array_length = rt::guard(array_length);
                        VisitResult::assign(
                            MapVisitResult::index_string(
                                &raw mut (*ret).array_lengths,
                                &raw const (*f).name_and_type.name,
                            ),
                            array_length,
                        );
                        rt::scoped!(Arguments, arguments = Arguments::new());
                        {
                            rt::temp!(t, [VisitResult; 3]);
                            rt::temp!(t_2, VisitResultVector);
                            VisitResultVector::assign_move(&raw mut arguments.parameters, {
                                VisitResultVector::construct(
                                    t_2.p(),
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            {
                                                let a = t.p() as *mut VisitResult;
                                                VisitResult::construct_copy(a, &raw const offset);

                                                VisitResult::construct_copy(a.add(1), array_length);

                                                VisitResult::construct_copy(a.add(2), array_element_size);
                                            }
                                            t.live()
                                        } as *const VisitResult,
                                        __size: 3,
                                    },
                                );
                                t_2.live()
                            });
                        }
                        {
                            rt::temp!(t, [basic_string<i8>; 1]);
                            rt::temp!(t_2, VectorStringAllocator);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, QualifiedName);
                            rt::temp!(t_5, Arguments);
                            rt::temp!(t_6, VectorTypePtrAllocator);
                            rt::temp!(t_7, VisitResult);
                            VisitResult::assign_move(&raw mut offset, {
                                rt::ok!(Self::generate_call_qualified_name(
                                    t_7.p(),
                                    this,
                                    {
                                        QualifiedName::construct_with_namespace_qualification(
                                            t_4.p(),
                                            {
                                                VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_2.p(), initializer_list::<basic_string<i8>> { __begin: {
                                            let a = t.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a, *TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        } as *const basic_string<i8>, __size: 1 });
                                                t_2.live()
                                            },
                                            {
                                                <basic_string<i8>>::construct_with_s(
                                                    t_3.p(),
                                                    c"AddIndexedFieldSizeToObjectSize".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_3.live()
                                            },
                                        );
                                        t_4.live()
                                    },
                                    {
                                        Arguments::construct_copy(t_5.p(), &raw const arguments);
                                        t_5.live()
                                    },
                                    {
                                        *t_6.p() = VectorTypePtrAllocator::new();
                                        t_6.live()
                                    },
                                    false
                                ));
                                t_7.live()
                            });
                        }
                    }
                }
                __wrap_iter::<*mut Field>::inc_2(&raw mut begin);
            }
        }
        if ResidueClass::single_value(&rt::ok!(ClassType::size(class_type))).to_bool() {
            {
                let mut t = rt::room!(ResidueClass);
                let mut t_2 = rt::room!(optional<usize>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, VisitResult);
                VisitResult::assign_move(&raw mut (*ret).size, {
                    VisitResult::construct(t_4.p(), rt::ok!(TypeOracle::get_const_int31_type()), {
                        utils::to_string(
                            t_3.p(),
                            optional::<usize>::deref_mut_3({
                                t_2 = ResidueClass::single_value({
                                    t = rt::ok!(ClassType::size(class_type));
                                    &raw const t
                                });
                                &raw mut t_2
                            }),
                        );
                        t_3.live()
                    });
                    t_4.live()
                });
            }
        } else {
            VisitResult::assign(&raw mut (*ret).size, &raw const offset);
        }
        if 1usize.wrapping_shl(ResidueClass::alignment_log2(&rt::ok!(ClassType::size(class_type))) as u32)
            < TargetArchitecture::tagged_size()
        {
            rt::scoped!(Arguments, arguments = Arguments::new());
            {
                rt::temp!(t, [VisitResult; 1]);
                rt::temp!(t_2, VisitResultVector);
                VisitResultVector::assign_move(&raw mut arguments.parameters, {
                    VisitResultVector::construct(
                        t_2.p(),
                        initializer_list::<VisitResult> {
                            __begin: {
                                let a = t.p() as *mut VisitResult;
                                VisitResult::construct_copy(a, &raw const (*ret).size);
                                t.live()
                            } as *const VisitResult,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
            }
            {
                rt::temp!(t, [basic_string<i8>; 1]);
                rt::temp!(t_2, VectorStringAllocator);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, QualifiedName);
                rt::temp!(t_5, Arguments);
                rt::temp!(t_6, VectorTypePtrAllocator);
                rt::temp!(t_7, VisitResult);
                VisitResult::assign_move(&raw mut (*ret).size, {
                    rt::ok!(Self::generate_call_qualified_name(
                        t_7.p(),
                        this,
                        {
                            QualifiedName::construct_with_namespace_qualification(
                                t_4.p(),
                                {
                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                        t_2.p(),
                                        initializer_list::<basic_string<i8>> {
                                            __begin: {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            }
                                                as *const basic_string<i8>,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"AlignTagged".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            Arguments::construct_copy(t_5.p(), &raw const arguments);
                            t_5.live()
                        },
                        {
                            *t_6.p() = VectorTypePtrAllocator::new();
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

    pub unsafe fn visit_new_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut NewExpression) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(this));
        let type_: *const Type = rt::ok!(TypeVisitor::compute_type((*expr).type_));
        let class_type: *const ClassType = ClassType::dynamic_cast_2(type_ as *const TypeBase);
        if class_type.is_null() {
            {
                report_error_i8_6::<43, Type, 9>(
                    rt::literal(b"type for new expression must be a class, \"\0"),
                    type_,
                    rt::literal(b"\" is not\0"),
                );
                return rt::nothing();
            };
        }
        if !ClassType::allow_instantiation(class_type) {
            // Classes that are only used for testing should never be instantiated.
            {
                report_error_5::<ClassType, [i8; 54]>(
                    class_type,
                    rt::literal(b" cannot be allocated with new (it's used for testing)\0"),
                );
                return rt::nothing();
            };
        }
        rt::local!(initializer_results, InitializerResults);
        rt::ok!(Self::visit_initializer_results(
            initializer_results,
            this,
            class_type,
            &raw const (*expr).initializers
        ));
        let _initializer_results = rt::guard(initializer_results);
        let map_field: *const Field = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(AggregateType::lookup_field(class_type as *const AggregateType, {
                <basic_string<i8>>::construct_with_s(t.p(), c"map".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }))
        };
        if *optional::<usize>::deref(&raw const (*map_field).offset) != 0 {
            {
                report_error::<*const [i8; 54], *const [i8; 54]>(rt::literal(
                    b"class initializers must have a map as first parameter\0",
                ));
                return rt::nothing();
            };
        }
        let initializer_fields = &raw const (*initializer_results).field_value_map;
        let it_object_map: __map_const_iterator<TreeConstIteratorStringValueTypeVisitResult> =
            MapVisitResult::find_const_string(initializer_fields, &raw const (*map_field).name_and_type.name);
        rt::scoped!(VisitResult, object_map = VisitResult::new());
        if ClassType::is_extern(class_type) {
            if eq_tree_const_iterator::<
                basic_string<i8>,
                VisitResult,
                __tree_node<ValueTypeVisitResult, PairStringBasicStringConstVisitResult>,
            >(it_object_map, MapVisitResult::end_const(initializer_fields))
            {
                {
                    report_error_i8_5::<17, *const basic_string<i8>, 21, *const basic_string<i8>>(
                        rt::literal(b"Constructor for \0"),
                        AggregateType::name(class_type as *const AggregateType),
                        rt::literal(b" needs Map argument!\0"),
                    );
                    return rt::nothing();
                };
            }
            VisitResult::assign(
                &raw mut object_map,
                &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeVisitResult>::arrow(
                    &raw const it_object_map,
                ))
                .second,
            );
        } else {
            if map::ne_tree_const_iterator::<
                basic_string<i8>,
                VisitResult,
                __tree_node<ValueTypeVisitResult, PairStringBasicStringConstVisitResult>,
            >(it_object_map, MapVisitResult::end_const(initializer_fields))
            {
                {
                    report_error_i8_5::<17, *const basic_string<i8>, 62, *const basic_string<i8>>(
                        rt::literal(b"Constructor for \0"),
                        AggregateType::name(class_type as *const AggregateType),
                        rt::literal(b" must not specify Map argument; it is automatically inserted.\0"),
                    );
                    return rt::nothing();
                };
            }
            rt::scoped!(Arguments, get_struct_map_arguments = Arguments::new());
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, VisitResult);
                VectorVisitResult::push_back_move_move_10(&raw mut get_struct_map_arguments.parameters.base, {
                    rt::ok!(cpp_constant(t_2.p(), rt::ok!(TypeOracle::get_constexpr_instance_type_type()), {
                        add_move_str(
                            t_3.p(),
                            {
                                capify_string_with_underscores(
                                    t.p(),
                                    AggregateType::name(class_type as *const AggregateType),
                                );
                                t.live()
                            },
                            c"_TYPE".as_ptr(),
                        );
                        t_3.live()
                    }));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, [basic_string<i8>; 1]);
                rt::temp!(t_2, VectorStringAllocator);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, QualifiedName);
                rt::temp!(t_6, Arguments);
                rt::temp!(t_7, VectorTypePtrAllocator);
                rt::temp!(t_5, VisitResult);
                VisitResult::assign_move(&raw mut object_map, {
                    rt::ok!(Self::generate_call_qualified_name(
                        t_5.p(),
                        this,
                        {
                            QualifiedName::construct_with_namespace_qualification(
                                t_4.p(),
                                {
                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                        t_2.p(),
                                        initializer_list::<basic_string<i8>> {
                                            __begin: {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            }
                                                as *const basic_string<i8>,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"GetInstanceTypeMap".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            Arguments::construct_copy(t_6.p(), &raw const get_struct_map_arguments);
                            t_6.live()
                        },
                        {
                            *t_7.p() = VectorTypePtrAllocator::new();
                            t_7.live()
                        },
                        false
                    ));
                    t_5.live()
                });
            }
            rt::local!(current_pos, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                current_pos,
                &raw mut (*expr).base.base.pos,
            );
            let _current_pos = rt::guard(current_pos);
            VectorIdentifier_2::insert_move_ptr_ptr___wrap_iter(
                &raw mut (*initializer_results).names,
                __wrap_iter::<*const *mut Identifier>::from_ptr(VectorIdentifier_2::begin(
                    &raw mut (*initializer_results).names,
                )),
                &mut make_node_identifier_str(c"map".as_ptr()),
            );
            VisitResult::assign(
                MapVisitResult::index_string(
                    &raw mut (*initializer_results).field_value_map,
                    &raw const (*map_field).name_and_type.name,
                ),
                &raw const object_map,
            );
        }
        {
            rt::temp!(t, VectorField);
            rt::ok!(Self::check_initializers_wellformed(
                this,
                AggregateType::name(class_type as *const AggregateType),
                {
                    rt::ok!(ClassType::compute_all_fields(t.p(), class_type));
                    t.live()
                },
                &raw const (*expr).initializers,
                !ClassType::is_extern(class_type)
            ));
        }
        rt::local!(layout, LayoutForInitialization);
        rt::ok!(Self::generate_layout_for_initialization(layout, this, class_type, initializer_results));
        let _layout = rt::guard(layout);
        rt::scoped!(Arguments, allocate_arguments = Arguments::new());
        VectorVisitResult::push_back_9(&raw mut allocate_arguments.parameters.base, &raw const (*layout).size);
        VectorVisitResult::push_back_9(&raw mut allocate_arguments.parameters.base, &raw const object_map);
        {
            rt::temp!(t, VisitResult);
            VectorVisitResult::push_back_move_move_10(&raw mut allocate_arguments.parameters.base, {
                rt::ok!(Self::generate_bool_constant(t.p(), this, (*expr).clear_padding));
                t.live()
            });
        }
        rt::local!(allocate_result, VisitResult);
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, VectorStringAllocator);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, QualifiedName);
            rt::temp!(t_5, Arguments);
            let mut t_6 = rt::room!([*const Type; 1]);
            rt::temp!(t_7, VectorTypePtrAllocator);
            rt::ok!(Self::generate_call_qualified_name(
                allocate_result,
                this,
                {
                    QualifiedName::construct_with_namespace_qualification(
                        t_4.p(),
                        {
                            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                t_2.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin: {
                                        let a = t.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::construct_with_s(
                                            a,
                                            *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    } as *const basic_string<i8>,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"AllocateFromNew".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                    );
                    t_4.live()
                },
                {
                    Arguments::construct_copy(t_5.p(), &raw const allocate_arguments);
                    t_5.live()
                },
                {
                    VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_7.p(),
                        initializer_list::<*const Type> {
                            __begin: {
                                t_6 = [class_type as *const Type];
                                &raw const t_6
                            } as *const *const Type,
                            __size: 1,
                        },
                    );
                    t_7.live()
                },
                false
            ));
        }
        let _allocate_result = rt::guard(allocate_result);
        {
            rt::temp!(t, VisitResult);
            rt::ok!(Self::initialize_class(
                this,
                class_type,
                {
                    VisitResult::construct_copy(t.p(), allocate_result);
                    t.live()
                },
                initializer_results,
                layout
            ));
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, [VisitResult; 1]);
            rt::temp!(t_3, Arguments);
            let mut t_4 = rt::room!([*const Type; 1]);
            rt::temp!(t_5, VectorTypePtrAllocator);
            rt::temp!(t_6, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut stack_scope, {
                rt::ok!(Self::generate_call(
                    t_6.p(),
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"%RawDownCast".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        {
                            let v = t_3.p();
                            VisitResultVector::construct(
                                &raw mut (*v).parameters,
                                initializer_list::<VisitResult> {
                                    __begin: {
                                        let a = t_2.p() as *mut VisitResult;
                                        VisitResult::construct_copy(a, allocate_result);
                                        t_2.live()
                                    } as *const VisitResult,
                                    __size: 1,
                                },
                            );

                            (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                        }
                        t_3.live()
                    },
                    {
                        VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                            t_5.p(),
                            initializer_list::<*const Type> {
                                __begin: {
                                    t_4 = [class_type as *const Type];
                                    &raw const t_4
                                } as *const *const Type,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    },
                    false
                ));
                t_6.live()
            }));
        }
    }

    pub unsafe fn visit_break_statement(this: *mut Self, stmt: *mut BreakStatement) -> *const Type {
        let mut break_label: optional<*mut Binding<LocalLabel>> = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Self::try_lookup_label(this, {
                <basic_string<i8>>::construct_with_s(t.p(), *BREAK_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                t.live()
            }))
        };
        if !break_label.to_bool() {
            {
                report_error::<*const [i8; 27], *const [i8; 27]>(rt::literal(b"break used outside of loop\0"));
                return rt::nothing();
            };
        }
        rt::ok!(CfgAssembler::goto(
            Self::assembler(this),
            (**optional::<*mut Binding<LocalLabel>>::deref_mut(&raw mut break_label)).base.block
        ));
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_continue_statement(this: *mut Self, stmt: *mut ContinueStatement) -> *const Type {
        let mut continue_label: optional<*mut Binding<LocalLabel>> = {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Self::try_lookup_label(this, {
                <basic_string<i8>>::construct_with_s(t.p(), *CONTINUE_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                t.live()
            }))
        };
        if !continue_label.to_bool() {
            {
                report_error::<*const [i8; 30], *const [i8; 30]>(rt::literal(b"continue used outside of loop\0"));
                return rt::nothing();
            };
        }
        rt::ok!(CfgAssembler::goto(
            Self::assembler(this),
            (**optional::<*mut Binding<LocalLabel>>::deref_mut(&raw mut continue_label)).base.block
        ));
        rt::ok!(TypeOracle::get_never_type())
    }

    pub unsafe fn visit_for_loop_statement(this: *mut Self, stmt: *mut ForLoopStatement) -> *const Type {
        rt::scoped!(
            BlockBindings<LocalValue>,
            loop_bindings = BlockBindings::<LocalValue>::new(ContextualVariableValueBindingsManager::get())
        );
        if (*stmt).var_declaration.to_bool() {
            rt::ok!(Self::visit_var_declaration_statement_with_block_bindings(
                this,
                *optional::<*mut VarDeclarationStatement>::deref_mut(&raw mut (*stmt).var_declaration),
                &raw mut loop_bindings
            ));
        }
        let body_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                false,
            )
        };
        let exit_block: *mut Block = {
            rt::temp!(t, OptionalTypePtrStack);
            CfgAssembler::new_block(
                Self::assembler(this),
                {
                    OptionalTypePtrStack::construct_from_v_3(t.p(), CfgAssembler::current_stack(Self::assembler(this)));
                    t.live()
                },
                false,
            )
        };
        let header_block: *mut Block = CfgAssembler::new_block(
            Self::assembler(this),
            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
            false,
        );
        rt::ok!(CfgAssembler::goto(Self::assembler(this), header_block));
        CfgAssembler::bind(Self::assembler(this), header_block);
        // The continue label is where "continue" statements jump to. If no action
        // expression is provided, we jump directly to the header.
        let mut continue_block = header_block;
        // The action label is only needed when an action expression was provided.
        let mut action_block: *mut Block = std::ptr::null_mut::<Block>();
        if (*stmt).action.to_bool() {
            action_block = CfgAssembler::new_block(
                Self::assembler(this),
                &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                false,
            );
            // The action expression needs to be executed on a continue.
            continue_block = action_block;
        }
        if (*stmt).test.to_bool() {
            rt::ok!(Self::generate_expression_branch(
                this,
                *optional::<*mut Expression>::deref_mut(&raw mut (*stmt).test),
                body_block,
                exit_block
            ));
        } else {
            rt::ok!(CfgAssembler::goto(Self::assembler(this), body_block));
        }
        CfgAssembler::bind(Self::assembler(this), body_block);
        {
            rt::local!(activator, BreakContinueActivator);
            BreakContinueActivator::construct(activator, exit_block, continue_block);
            let _activator = rt::guard(activator);
            let body_result: *const Type = rt::ok!(Self::visit_statement(this, (*stmt).body));
            if body_result != rt::ok!(TypeOracle::get_never_type()) {
                rt::ok!(CfgAssembler::goto(Self::assembler(this), continue_block));
            }
        }
        if (*stmt).action.to_bool() {
            CfgAssembler::bind(Self::assembler(this), action_block);
            let action_result: *const Type =
                rt::ok!(Self::visit_statement(this, *optional::<*mut Statement>::deref_mut(&raw mut (*stmt).action)));
            if action_result != rt::ok!(TypeOracle::get_never_type()) {
                rt::ok!(CfgAssembler::goto(Self::assembler(this), header_block));
            }
        }
        CfgAssembler::bind(Self::assembler(this), exit_block);
        rt::ok!(TypeOracle::get_void_type())
    }

    pub unsafe fn visit_spread_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut SpreadExpression) {
        {
            report_error::<*const [i8; 96], *const [i8; 96]>(rt::literal(
                b"spread operators are only currently supported in indexed class field initialization expressions\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn generate_rust(this: *mut Self, dir: *const basic_string<i8>) {
        {
            rt::local!(range, VectorSourceId);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for file in rt::values(VectorSourceId::begin(range).__i, VectorSourceId::end(range).__i) {
                let mut code = rt::room!(basic_string<i8>);
                basic_stringstream::str(&raw mut code, &raw const (*GlobalContext::generated_per_file(file)).rust_file);
                let _code = rt::guard(&raw mut code);
                if !<basic_string<i8>>::empty(&raw const code) {
                    rt::ok!(RustBorder::add_file(file, &raw const code));
                }
            }
        }
        {
            rt::local!(range, MapStringBasicStringString);
            rt::ok!(RustBorder::files(range));
            let _range = rt::guard(range);
            let mut begin: __map_iterator<TreeIteratorStringBasicStringConst> =
                MapStringBasicStringString::begin_4(range);
            let end: __map_iterator<TreeIteratorStringBasicStringConst> = MapStringBasicStringString::end_4(range);
            while ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(begin, end)
            {
                let parts = __map_iterator::<TreeIteratorStringBasicStringConst>::deref(&raw const begin)
                    as *const PairStringBasicStringConstStringBasicStringConst;
                let name = &raw const (*parts).first;
                let content = &raw const (*parts).second;
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    Self::write_file(
                        this,
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), dir, c"/".as_ptr());
                                    t.live()
                                },
                                name,
                            );
                            t_2.live()
                        },
                        content,
                    );
                }
                __map_iterator::<TreeIteratorStringBasicStringConst>::inc(&raw mut begin);
            }
        }
    }

    pub unsafe fn generate_implementation(this: *mut Self, dir: *const basic_string<i8>) {
        {
            rt::local!(range, VectorSourceId);
            SourceFileMap::all_sources(range);
            let _range = rt::guard(range);
            for file in rt::values(VectorSourceId::begin(range).__i, VectorSourceId::end(range).__i) {
                let mut base_filename = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_move(
                        &raw mut base_filename,
                        {
                            add_str_string(t.p(), dir, c"/".as_ptr());
                            t.live()
                        },
                        {
                            rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t_2.p(), file));
                            t_2.live()
                        },
                    );
                }
                let _base_filename = rt::guard(&raw mut base_filename);
                let streams: *mut PerFileStreams = GlobalContext::generated_per_file(file);
                let mut csa_cc = rt::room!(basic_string<i8>);
                basic_stringstream::str(&raw mut csa_cc, &raw const (*streams).csa_ccfile);
                let _csa_cc = rt::guard(&raw mut csa_cc);
                // Insert missing builtin includes where the marker is.
                {
                    let pos: usize = <basic_string<i8>>::find_str(&raw const csa_cc, *BUILTIN_INCLUDES_MARKER.p(), 0);
                    let _cmp: bool = cmp_ne_impl_usize(pos, usize::MAX);
                    rt::check!(_cmp, v8_fatal, c"pos != std::string::npos");
                    rt::local!(includes, basic_string<i8>);
                    <basic_string<i8>>::construct(includes);
                    let _includes = rt::guard(includes);
                    let mut begin: TreeConstIteratorSourceId =
                        SetSourceId::begin_2(&raw mut (*streams).required_builtin_includes);
                    let end: TreeConstIteratorSourceId =
                        SetSourceId::end_2(&raw mut (*streams).required_builtin_includes);
                    while ne_tree_const_iterator::<SourceId, __tree_node_2<SourceId>>(begin, end) {
                        'next: {
                            let include: *const SourceId =
                                TreeConstIteratorSourceId::deref::<SourceId>(&raw const begin);
                            // A field built from the layout JSON is positioned at the C++
                            // header that declares it, which has no generated counterpart to
                            // include.
                            if {
                                rt::temp!(t, basic_string<i8>);
                                !string_ends_with(SourceFileMap::path_from_v8_root(*include), {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c".tq".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                })
                            } {
                                break 'next;
                            }
                            rt::local!(include_file, basic_string<i8>);
                            rt::ok!(SourceFileMap::path_from_v8_root_without_extension(include_file, *include));
                            let _include_file = rt::guard(include_file);
                            <basic_string<i8>>::add_assign_2(includes, c"#include \"torque-generated/".as_ptr());
                            <basic_string<i8>>::add_assign(includes, include_file);
                            <basic_string<i8>>::add_assign_2(includes, c"-tq-csa.h\"\n".as_ptr());
                        }
                        TreeConstIteratorSourceId::inc(&raw mut begin);
                    }
                    let diff = (<basic_string<i8>>::size(includes) as isize)
                        .wrapping_sub(rt::strlen(*BUILTIN_INCLUDES_MARKER.p()) as isize);
                    for rule in rt::each(
                        VectorKytheInlineMetadata::begin(&raw mut (*streams).csa_cc_rules).__i,
                        VectorKytheInlineMetadata::end(&raw mut (*streams).csa_cc_rules).__i,
                    ) {
                        if (*rule).begin as isize >= pos as isize {
                            (*rule).begin = (*rule).begin.wrapping_add(diff as usize);
                            (*rule).end = (*rule).end.wrapping_add(diff as usize);
                        }
                    }
                    <basic_string<i8>>::replace(
                        &raw mut csa_cc,
                        pos,
                        rt::strlen(*BUILTIN_INCLUDES_MARKER.p()),
                        includes,
                    );
                }
                if GlobalContext::has_kythe_inline_metadata() {
                    rt::local!(ss, basic_stringstream);
                    basic_stringstream::construct(ss);
                    let _ss = rt::guard(ss);
                    emit_kythe_inline_metadata(
                        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        &raw const (*streams).csa_cc_rules,
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::add_assign(&raw mut csa_cc, {
                            basic_stringstream::str(t.p(), ss);
                            t.live()
                        });
                    }
                }
                // TODO(torque-builder): Pass file directly.
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::write_file(
                        this,
                        {
                            add_str_string(t.p(), &raw const base_filename, c"-tq-csa.cc".as_ptr());
                            t.live()
                        },
                        &raw const csa_cc,
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    Self::write_file(
                        this,
                        {
                            add_str_string(t.p(), &raw const base_filename, c"-tq-csa.h".as_ptr());
                            t.live()
                        },
                        {
                            basic_stringstream::str(t_2.p(), &raw const (*streams).csa_headerfile);
                            t_2.live()
                        },
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    Self::write_file(
                        this,
                        {
                            add_str_string(t.p(), &raw const base_filename, c"-tq.cc".as_ptr());
                            t.live()
                        },
                        {
                            basic_stringstream::str(t_2.p(), &raw const (*streams).class_definition_ccfile);
                            t_2.live()
                        },
                    );
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_str_string(t.p(), dir, c"/debug-macros.h".as_ptr());
                    t.live()
                },
                {
                    basic_stringstream::str(t_2.p(), &raw const (*this).debug_macros_h);
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_str_string(t.p(), dir, c"/debug-macros.cc".as_ptr());
                    t.live()
                },
                {
                    basic_stringstream::str(t_2.p(), &raw const (*this).debug_macros_cc);
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn generate_macro_function_declaration(ret: *mut Function, this: *mut Self, macro_: *mut Macro) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Self::generate_function(
                ret,
                this,
                std::ptr::null_mut::<Class>(),
                {
                    if matches!((*this).output_type, OutputType::CCDebug) {
                        ((**(macro_ as *const *const CallableVtable)).cc_debug_name)(t.p(), macro_ as *const Callable);
                    } else {
                        <basic_string<i8>>::construct_copy(t.p(), Callable::external_name(macro_ as *const Callable));
                    }
                    t.live()
                },
                Callable::signature(macro_ as *const Callable),
                Callable::parameter_names(macro_ as *const Callable),
                /* pass_code_assembler_state= */ true,
                /* generated_parameter_names= */ std::ptr::null_mut::<VectorStringAllocator>()
            ));
        }
        let _f = rt::guard(ret);
        // Emit `anchor_anchor` (`/kythe/edge/ref/call`) metadata on standalone
        // `*-tq-csa.{h,cc}` macro declarations/definitions rather than
        // `anchor_defines` (`%/kythe/edge/generates`) because Kythe's `generates`
        // collapsing currently only merges `defines` and incoming calls, not outgoing
        // `ref/call` edges where the generated C++ function is the caller
        // (b/541055917).
        let ident_pos: SourcePosition = Declarable::identifier_position(macro_ as *const Declarable);
        if GlobalContext::has_kythe_inline_metadata()
            && matches!((*this).output_type, OutputType::CSA)
            && SourcePosition::is_valid(&raw const ident_pos)
        {
            let src_begin = ident_pos.start.offset as usize;
            let src_end = ident_pos.end.offset as usize;
            rt::local!(vname_path, basic_string<i8>);
            kythe_source_file_path(vname_path, ident_pos.source);
            let _vname_path = rt::guard(vname_path);
            {
                rt::temp!(t, GenerateMacroFunctionDeclarationClosure);
                rt::temp!(t_2, function_7<*mut basic_ostream, usize>);
                Function::set_kythe_callback(ret, {
                    <function_7<*mut basic_ostream, usize>>::construct_2::<GenerateMacroFunctionDeclarationClosure>(
                        t_2.p(),
                        {
                            let v = t.p();
                            (*v).src_begin = src_begin;
                            (*v).src_end = src_end;
                            <basic_string<i8>>::construct_move(&raw mut (*v).vname_path, vname_path);
                            t.live()
                        },
                    );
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
    pub vname_path: basic_string<i8>,
}

impl GenerateMacroFunctionDeclarationClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).src_begin = (*p1).src_begin;
        (*this).src_end = (*p1).src_end;
        <basic_string<i8>>::construct_copy(&raw mut (*this).vname_path, &raw const (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).src_begin = (*p1).src_begin;
        (*this).src_end = (*p1).src_end;
        <basic_string<i8>>::construct_move(&raw mut (*this).vname_path, &raw mut (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream, begin: usize, end: usize) {
        if ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::has_scope() {
            let streams = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
            if !streams.is_null() {
                if stream
                    == (&raw mut (*streams).csa_headerfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, KytheInlineMetadata);
                        VectorKytheInlineMetadata::push_back_move_move_10(&raw mut (*streams).csa_header_rules, {
                            KytheInlineMetadata::call_anchor(
                                t_2.p(),
                                begin,
                                end,
                                (*this).src_begin,
                                (*this).src_end,
                                {
                                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).vname_path);
                                    t.live()
                                },
                            );
                            t_2.live()
                        });
                    }
                } else if stream
                    == (&raw mut (*streams).csa_ccfile as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, KytheInlineMetadata);
                        VectorKytheInlineMetadata::push_back_move_move_10(&raw mut (*streams).csa_cc_rules, {
                            KytheInlineMetadata::call_anchor(
                                t_2.p(),
                                begin,
                                end,
                                (*this).src_begin,
                                (*this).src_end,
                                {
                                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).vname_path);
                                    t.live()
                                },
                            );
                            t_2.live()
                        });
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).vname_path); }
}

impl rt::Destroy for GenerateMacroFunctionDeclarationClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenerateMacroFunctionDeclarationClosure) {
        GenerateMacroFunctionDeclarationClosure::destroy(this)
    }
}

impl ConstructCopy for GenerateMacroFunctionDeclarationClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        GenerateMacroFunctionDeclarationClosure::construct_copy(this, p1)
    }
}

impl builtins_collections_gen::Call<*mut basic_ostream, usize, usize> for GenerateMacroFunctionDeclarationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream, begin: usize, end: usize) {
        GenerateMacroFunctionDeclarationClosure::call(this, stream, begin, end)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for GenerateMacroFunctionDeclarationClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GenerateMacroFunctionDeclarationClosure::destroy(this) }
}

pub static GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(
        c"ZN2v88internal6torque21ImplementationVisitor32GenerateMacroFunctionDeclarationEPNS1_5MacroEE3$_0",
    ));

impl ImplementationVisitor {
    pub unsafe fn generate_function(
        ret: *mut Function,
        this: *mut Self,
        owner: *mut Class,
        name: *const basic_string<i8>,
        signature: *const Signature,
        parameter_names: *const VectorIdentifier_2,
        pass_code_assembler_state: bool,
        generated_parameter_names: *mut VectorStringAllocator,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            Function::construct(ret, owner, {
                <basic_string<i8>>::construct_copy(t.p(), name);
                t.live()
            });
        }
        let _f = rt::guard(ret);
        Function::set_inline(ret, false);
        // Set return type.
        // TODO(torque-builder): Consider an overload of set_return_type that handles
        // this.
        if Type::is_void_or_never((*signature).return_type) {
            {
                rt::temp!(t, basic_string<i8>);
                Function::set_return_type(ret, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"void".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        } else if matches!((*this).output_type, OutputType::CCDebug) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                Function::set_return_type(ret, {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move_move(
                                t_4.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Value<".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    rt::ok!(((**((*signature).return_type as *const *const TypeVtable))
                                        .get_debug_type)(
                                        t_2.p(), (*signature).return_type
                                    ));
                                    t_2.live()
                                },
                            );
                            t_4.live()
                        },
                        c">".as_ptr(),
                    );
                    t_3.live()
                });
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                Function::set_return_type(ret, {
                    if ((**((*signature).return_type as *const *const TypeVtable)).is_constexpr)(
                        (*signature).return_type,
                    ) {
                        rt::ok!(Type::tagglified_cpp_type_name(t.p(), (*signature).return_type));
                    } else {
                        rt::ok!(Type::get_generated_type_name(t.p(), (*signature).return_type));
                    }
                    t.live()
                });
            }
        }
        let mut ignore_first_parameter = true;
        if matches!((*this).output_type, OutputType::CCDebug) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                Function::add_parameter(
                    ret,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"d::MemoryAccessor".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"accessor".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    {
                        <basic_string<i8>>::construct(t_3.p());
                        t_3.live()
                    },
                );
            }
        } else if matches!((*this).output_type, OutputType::CSA) && pass_code_assembler_state {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                Function::add_parameter(
                    ret,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"compiler::CodeAssemblerState*".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"state_".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    {
                        <basic_string<i8>>::construct(t_3.p());
                        t_3.live()
                    },
                );
            }
        } else {
            ignore_first_parameter = false;
        }
        // TODO(torque-builder): Consider an overload for add_parameter that handles
        // this.
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(Signature::types(signature)) {
            {
                let parameter_type = *VectorTypePtrAllocator::index_const(Signature::types(signature), i);
                rt::local!(type_, basic_string<i8>);
                <basic_string<i8>>::construct(type_);
                let _type = rt::guard(type_);
                if matches!((*this).output_type, OutputType::CCDebug) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::assign_move(type_, {
                            rt::ok!(((**(parameter_type as *const *const TypeVtable)).get_debug_type)(
                                t.p(),
                                parameter_type
                            ));
                            t.live()
                        });
                    }
                } else if ((**(parameter_type as *const *const TypeVtable)).is_constexpr)(parameter_type) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::assign_move(type_, {
                            rt::ok!(Type::tagglified_cpp_type_name(t.p(), parameter_type));
                            t.live()
                        });
                    }
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::assign_move(type_, {
                            rt::ok!(Type::get_generated_type_name(t.p(), parameter_type));
                            t.live()
                        });
                    }
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    Function::add_parameter(
                        ret,
                        {
                            <basic_string<i8>>::construct_move(t.p(), type_);
                            t.live()
                        },
                        {
                            Self::external_parameter_name(t_3.p(), this, {
                                if i < VectorIdentifier_2::size(parameter_names) {
                                    <basic_string<i8>>::construct_copy(
                                        t_2.p(),
                                        &raw const (**VectorIdentifier_2::index_const(parameter_names, i)).value,
                                    );
                                } else {
                                    to_string_usize(t_2.p(), i);
                                }
                                t_2.live()
                            });
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct(t_4.p());
                            t_4.live()
                        },
                    );
                }
            }
            i += 1;
        }
        for label_info in rt::each(
            VectorLabelDeclaration::begin_const(&raw const (*signature).labels).__i,
            VectorLabelDeclaration::end_const(&raw const (*signature).labels).__i,
        ) {
            if matches!((*this).output_type, OutputType::CCDebug) {
                {
                    report_error::<*const [i8; 57], *const [i8; 57]>(rt::literal(
                        b"Macros that generate runtime code can't have label exits\0",
                    ));
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                Function::add_parameter(
                    ret,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"compiler::CodeAssemblerLabel*".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        Self::external_label_name(t_2.p(), this, &raw const (*(*label_info).name).value);
                        t_2.live()
                    },
                    {
                        <basic_string<i8>>::construct(t_3.p());
                        t_3.live()
                    },
                );
            }
            let mut i: usize = 0;
            for type_ in rt::values(
                VectorTypePtrAllocator::begin_const(&raw const (*label_info).types).__i,
                VectorTypePtrAllocator::end_const(&raw const (*label_info).types).__i,
            ) {
                rt::local!(generated_type_name, basic_string<i8>);
                <basic_string<i8>>::construct(generated_type_name);
                let _generated_type_name = rt::guard(generated_type_name);
                if Type::struct_supertype(type_).to_bool() {
                    <basic_string<i8>>::assign_str_2(
                        generated_type_name,
                        c"\n#error no structs allowed in labels\n".as_ptr(),
                    );
                } else {
                    <basic_string<i8>>::assign_str_2(
                        generated_type_name,
                        c"compiler::TypedCodeAssemblerVariable<".as_ptr(),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::add_assign(generated_type_name, {
                            rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
                            t.live()
                        });
                    }
                    <basic_string<i8>>::add_assign_2(generated_type_name, c">*".as_ptr());
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    Function::add_parameter(
                        ret,
                        {
                            <basic_string<i8>>::construct_copy(t.p(), generated_type_name);
                            t.live()
                        },
                        {
                            Self::external_label_parameter_name(
                                t_2.p(),
                                this,
                                &raw const (*(*label_info).name).value,
                                i,
                            );
                            t_2.live()
                        },
                        {
                            <basic_string<i8>>::construct(t_3.p());
                            t_3.live()
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        if !generated_parameter_names.is_null() {
            {
                rt::temp!(t, VectorStringAllocator);
                VectorStringAllocator::assign_move_vector_move_2(generated_parameter_names, {
                    Function::get_parameter_names(t.p(), ret);
                    t.live()
                });
            }
            if ignore_first_parameter {
                VectorStringAllocator::erase_string(
                    generated_parameter_names,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(
                        generated_parameter_names,
                    )),
                );
            }
        }
        core::mem::forget(_f);
    }
}

pub unsafe fn fail_callable_lookup(
    reason: *const basic_string<i8>,
    name: *const QualifiedName,
    parameter_types: *const VectorTypePtrAllocator,
    labels: *const VectorLocalLabelBindingPtrAllocator,
    candidates: *const VectorSignature,
    inapplicable_generics: *mut VectorGenericCallablePtrPairAllocator,
) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    print_str(
        rt::ok!(print_type_ptr(
            print_str(
                print_qualified_name(
                    print_str(
                        print_string(
                            print_str(
                                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"\n".as_ptr()
                            ),
                            reason
                        ),
                        c": \n  ".as_ptr()
                    ),
                    name
                ),
                c"(".as_ptr()
            ),
            parameter_types
        )),
        c")".as_ptr(),
    );
    if !VectorLocalLabelBindingPtrAllocator::empty(labels) {
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c" labels ".as_ptr(),
        );
        let mut i: usize = 0;
        while i < VectorLocalLabelBindingPtrAllocator::size(labels) {
            print_str(
                rt::ok!(print_type_ptr(
                    print_str(
                        print_string(
                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            Binding::<LocalLabel>::name(*VectorLocalLabelBindingPtrAllocator::index_const(labels, i))
                        ),
                        c"(".as_ptr()
                    ),
                    &raw const (**VectorLocalLabelBindingPtrAllocator::index_const(labels, i)).base.parameter_types
                )),
                c")".as_ptr(),
            );
            i += 1;
        }
    }
    print_str(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        c"\ncandidates are:".as_ptr(),
    );
    {
        for signature in
            rt::each(VectorSignature::begin_const(candidates).__i, VectorSignature::end_const(candidates).__i)
        {
            print_qualified_name(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\n  ".as_ptr(),
                ),
                name,
            );
            rt::ok!(print_signature(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                signature,
                false
            ));
        }
    }
    if !VectorGenericCallablePtrPairAllocator::empty(inapplicable_generics) {
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"\nfailed to instantiate all of these generic declarations:".as_ptr(),
        );
        for failure in rt::each(
            VectorGenericCallablePtrPairAllocator::begin_const(inapplicable_generics).__i,
            VectorGenericCallablePtrPairAllocator::end_const(inapplicable_generics).__i,
        ) {
            let generic = (*failure).first;
            let fail_reason = &raw const (*failure).second;
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"\n  ".as_ptr(),
                                        ),
                                        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                                            generic
                                                as *const GenericDeclarableVtable<
                                                    *mut Callable,
                                                    *mut GenericCallableDeclaration,
                                                >,
                                        ),
                                    ),
                                    c" defined at ".as_ptr(),
                                ),
                                {
                                    position_as_string(t.p(), Declarable::position(generic as *const Declarable));
                                    t.live()
                                },
                            ),
                            c":\n    ".as_ptr(),
                        ),
                        fail_reason,
                    ),
                    c"\n".as_ptr(),
                );
            }
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        {
            report_error::<*mut basic_string<i8>, basic_string<i8>>({
                basic_stringstream::str(t.p(), stream);
                t.live()
            });
            return rt::nothing();
        }
    }
}

pub unsafe fn get_or_create_specialization(key: *const SpecializationKey<GenericCallable>) -> *mut Callable {
    let mut specialization: optional<*mut Callable> =
        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::get_specialization(
            (*key).generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            &raw const (*key).specialized_types,
        );
    if specialization.to_bool() {
        return *optional::<*mut Callable>::deref_mut(&raw mut specialization);
    }
    rt::ok!(DeclarationVisitor::specialize_implicit(key))
}

impl ImplementationVisitor {
    pub unsafe fn try_lookup_local_value(
        this: *mut Self,
        name: *const basic_string<i8>,
    ) -> optional<*mut Binding<LocalValue>> {
        rt::ok!(BindingsManager::<LocalValue>::try_lookup(ContextualVariableValueBindingsManager::get(), name))
    }

    pub unsafe fn try_lookup_label(
        this: *mut Self,
        name: *const basic_string<i8>,
    ) -> optional<*mut Binding<LocalLabel>> {
        rt::ok!(BindingsManager::<LocalLabel>::try_lookup(ContextualVariableLabelBindingsManager::get(), name))
    }

    pub unsafe fn lookup_label(this: *mut Self, name: *const basic_string<i8>) -> *mut Binding<LocalLabel> {
        let mut label: optional<*mut Binding<LocalLabel>> = rt::ok!(Self::try_lookup_label(this, name));
        if !label.to_bool() {
            {
                report_error_i8_4::<19, *const basic_string<i8>, *const basic_string<i8>>(
                    rt::literal(b"cannot find label \0"),
                    name,
                );
                return rt::nothing();
            };
        }
        *optional::<*mut Binding<LocalLabel>>::deref_mut(&raw mut label)
    }

    pub unsafe fn lookup_simple_label(this: *mut Self, name: *const basic_string<i8>) -> *mut Block {
        let label = Self::lookup_label(this, name) as *mut LocalLabel;
        if !VectorTypePtrAllocator::empty(&raw const (*label).parameter_types) {
            report_error_type_ptr_vector_ref(
                rt::literal(b"label \0"),
                name,
                rt::literal(b"was expected to have no parameters, but has parameters (\0"),
                &raw mut (*label).parameter_types,
                rt::literal(b")\0"),
            );
        }
        (*label).block
    }

    /// Try to lookup a callable with the provided argument types. Do not report
    /// an error if no matching callable was found, but return false instead.
    /// This is used to test the presence of overloaded field accessors.
    pub unsafe fn test_lookup_callable(
        this: *mut Self,
        name: *const QualifiedName,
        parameter_types: *const VectorTypePtrAllocator,
    ) -> bool {
        rt::temp!(t, VectorDeclarablePtrAllocator);
        rt::temp!(t_2, VectorLocalLabelBindingPtrAllocator);
        rt::temp!(t_3, VectorTypePtrAllocator);
        !rt::ok!(Self::lookup_callable_declaration_container_declarable(
            this,
            name,
            {
                rt::ok!(Declarations::try_lookup(t.p(), name));
                t.live()
            },
            parameter_types,
            {
                *t_2.p() = VectorLocalLabelBindingPtrAllocator::new();
                t_2.live()
            },
            {
                *t_3.p() = VectorTypePtrAllocator::new();
                t_3.live()
            },
            true
        ))
        .is_null()
    }

    pub unsafe fn infer_specialization_types(
        ret: *mut TypeArgumentInference,
        this: *mut Self,
        generic: *mut GenericCallable,
        explicit_specialization_types: *const VectorTypePtrAllocator,
        explicit_arguments: *const VectorTypePtrAllocator,
    ) {
        rt::scoped!(VectorTypePtrOptionalAllocator, all_arguments = VectorTypePtrOptionalAllocator::new());
        let parameters =
            &raw const (*GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::declaration(
                generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
            ))
            .parameters;
        let mut i: usize = 0;
        while i < (*parameters).implicit_count {
            let mut val: optional<*mut Binding<LocalValue>> = rt::ok!(Self::try_lookup_local_value(
                this,
                &raw const (**VectorIdentifier_2::index_const(&raw const (*parameters).names, i)).value
            ));
            {
                rt::temp!(t, LocationReference);
                VectorTypePtrOptionalAllocator::push_back_move_move_5(
                    &raw mut all_arguments,
                    if val.to_bool() {
                        rt::ok!(LocationReference::referenced_type({
                            rt::ok!(LocalValue::get_location_reference(
                                t.p(),
                                *optional::<*mut Binding<LocalValue>>::deref_mut(&raw mut val) as *mut LocalValue,
                                *optional::<*mut Binding<LocalValue>>::deref_mut(&raw mut val)
                            ));
                            t.live()
                        }))
                    } else {
                        optional::<*const Type>::from_nullopt_t_nullopt_t_2(NULLOPT)
                    },
                );
            }
            i += 1;
        }
        for explicit_argument in rt::values(
            VectorTypePtrAllocator::begin_const(explicit_arguments).__i,
            VectorTypePtrAllocator::end_const(explicit_arguments).__i,
        ) {
            VectorTypePtrOptionalAllocator::push_back_move_move_5(
                &raw mut all_arguments,
                optional::<*const Type>::from_v_ref(explicit_argument),
            );
        }
        rt::ok!(GenericCallable::infer_specialization_types(
            ret,
            generic,
            explicit_specialization_types,
            &raw const all_arguments
        ));
    }

    pub unsafe fn lookup_callable_declaration_container_declarable(
        this: *mut Self,
        name: *const QualifiedName,
        declaration_container: *const VectorDeclarablePtrAllocator,
        parameter_types: *const VectorTypePtrAllocator,
        labels: *const VectorLocalLabelBindingPtrAllocator,
        specialization_types: *const VectorTypePtrAllocator,
        silence_errors: bool,
    ) -> *mut Callable {
        rt::scoped!(VectorDeclarablePtrAllocator, overloads = VectorDeclarablePtrAllocator::new());
        rt::scoped!(VectorSignature, overload_signatures = VectorSignature::new());
        rt::scoped!(
            VectorGenericCallablePtrPairAllocator,
            inapplicable_generics = VectorGenericCallablePtrPairAllocator::new()
        );
        for declarable in rt::values(
            VectorDeclarablePtrAllocator::begin_const(declaration_container).__i,
            VectorDeclarablePtrAllocator::end_const(declaration_container).__i,
        ) {
            let generic: *mut GenericCallable = GenericCallable::dynamic_cast(declarable);
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(Self::infer_specialization_types(
                    inference,
                    this,
                    generic,
                    specialization_types,
                    parameter_types
                ));
                let _inference = rt::guard(inference);
                if TypeArgumentInference::has_failed(inference) {
                    {
                        rt::temp!(t, PairGenericCallable);
                        VectorGenericCallablePtrPairAllocator::push_back_move_move_8(&raw mut inapplicable_generics, {
                            make_pair_ref::<*mut GenericCallable, basic_string<i8>, *const basic_string<i8>>(
                                t.p(),
                                generic,
                                TypeArgumentInference::get_failure_reason(inference),
                            );
                            t.live()
                        });
                    }
                    continue;
                }
                VectorDeclarablePtrAllocator::push_back_move_move_5(&raw mut overloads, generic as *mut Declarable);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::temp!(t_2, Signature);
                    VectorSignature::push_back_move_move_10(&raw mut overload_signatures, {
                        rt::ok!(DeclarationVisitor::make_specialized_signature(t_2.p(), {
                            let v = t.p();
                            (*v).generic = generic;
                            TypeArgumentInference::get_result(&raw mut (*v).specialized_types, inference);
                            t.live()
                        }));
                        t_2.live()
                    });
                }
            } else {
                let callable: *mut Callable = Callable::dynamic_cast(declarable);
                if !callable.is_null() {
                    VectorDeclarablePtrAllocator::push_back_move_move_5(
                        &raw mut overloads,
                        callable as *mut Declarable,
                    );
                    VectorSignature::push_back_9(&raw mut overload_signatures, Callable::signature(callable));
                }
            }
        }
        // Indices of candidates in overloads/overload_signatures.
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, candidates = VectorElementOfImplCorpusTypeAllocator::new());
        {
            let mut i: usize = 0;
            while i < VectorDeclarablePtrAllocator::size(&raw const overloads) {
                let signature = VectorSignature::index(&raw mut overload_signatures, i) as *const Signature;
                if rt::ok!(is_compatible_signature(
                    signature,
                    parameter_types,
                    VectorLocalLabelBindingPtrAllocator::size(labels)
                )) {
                    VectorElementOfImplCorpusTypeAllocator::push_back_usize(&raw mut candidates, i);
                }
                i = i.wrapping_add(1);
            }
        }
        if VectorDeclarablePtrAllocator::empty(&raw const overloads)
            && VectorGenericCallablePtrPairAllocator::empty(&raw const inapplicable_generics)
        {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            print_qualified_name(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"no matching declaration found for ".as_ptr(),
                ),
                name,
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        } else if VectorElementOfImplCorpusTypeAllocator::empty(&raw const candidates) {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, VectorGenericCallablePtrPairAllocator);
                rt::ok!(fail_callable_lookup(
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"cannot find suitable callable with name".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    name,
                    parameter_types,
                    labels,
                    &raw const overload_signatures,
                    {
                        VectorGenericCallablePtrPairAllocator::construct_copy_3(
                            t_2.p(),
                            &raw const inapplicable_generics,
                        );
                        t_2.live()
                    }
                ));
            }
        }
        let is_better_candidate = LookupCallableClosureDeclarable {
            overload_signatures: &raw mut overload_signatures,
            types: parameter_types,
        };
        let best = *rt::ok!(min_element::<LookupCallableClosureDeclarable>(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut candidates),
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut candidates),
            is_better_candidate
        ))
        .deref();
        // This check is contained in libstdc++'s std::min_element.
        for candidate in rt::values(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut candidates).__i,
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut candidates).__i,
        ) {
            if candidate != best
                && !rt::ok!(LookupCallableClosureDeclarable::call(&raw const is_better_candidate, best, candidate))
            {
                rt::scoped!(VectorSignature, candidate_signatures = VectorSignature::new());
                VectorSignature::reserve_12(
                    &raw mut candidate_signatures,
                    VectorElementOfImplCorpusTypeAllocator::size(&raw const candidates),
                );
                for i in rt::values(
                    VectorElementOfImplCorpusTypeAllocator::begin(&raw mut candidates).__i,
                    VectorElementOfImplCorpusTypeAllocator::end(&raw mut candidates).__i,
                ) {
                    VectorSignature::push_back_9(
                        &raw mut candidate_signatures,
                        VectorSignature::index(&raw mut overload_signatures, i),
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, VectorGenericCallablePtrPairAllocator);
                    rt::ok!(fail_callable_lookup(
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"ambiguous callable ".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        name,
                        parameter_types,
                        labels,
                        &raw const candidate_signatures,
                        {
                            VectorGenericCallablePtrPairAllocator::construct_copy_3(
                                t_2.p(),
                                &raw const inapplicable_generics,
                            );
                            t_2.live()
                        }
                    ));
                }
            }
        }
        let result: *mut Callable = {
            let generic: *mut GenericCallable =
                GenericCallable::dynamic_cast(*VectorDeclarablePtrAllocator::index(&raw mut overloads, best));
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(Self::infer_specialization_types(
                    inference,
                    this,
                    generic,
                    specialization_types,
                    parameter_types
                ));
                let _inference = rt::guard(inference);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::ok!(get_or_create_specialization({
                        let v = t.p();
                        (*v).generic = generic;
                        TypeArgumentInference::get_result(&raw mut (*v).specialized_types, inference);
                        t.live()
                    }))
                }
            } else {
                Callable::cast(*VectorDeclarablePtrAllocator::index(&raw mut overloads, best))
            }
        };
        let caller_size: usize = VectorTypePtrAllocator::size(parameter_types);
        let callee_size: usize = VectorTypePtrAllocator::size(Signature::types(Callable::signature(result)))
            .wrapping_sub((*Callable::signature(result)).implicit_count);
        if caller_size != callee_size && !(*Callable::signature(result)).parameter_types.var_args {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                rt::ok!(print_callable(
                                    print_str(
                                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"parameter count mismatch calling ".as_ptr()
                                    ),
                                    result
                                )),
                                c" - expected ".as_ptr(),
                            ),
                            {
                                to_string_usize(t.p(), callee_size);
                                t.live()
                            },
                        ),
                        c", found ".as_ptr(),
                    ),
                    {
                        to_string_usize(t_2.p(), caller_size);
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        result
    }

    pub unsafe fn lookup_callable_declaration_container_method(
        this: *mut Self,
        name: *const QualifiedName,
        declaration_container: *const VectorMethod,
        parameter_types: *const VectorTypePtrAllocator,
        labels: *const VectorLocalLabelBindingPtrAllocator,
        specialization_types: *const VectorTypePtrAllocator,
        silence_errors: bool,
    ) -> *mut Callable {
        rt::scoped!(VectorDeclarablePtrAllocator, overloads = VectorDeclarablePtrAllocator::new());
        rt::scoped!(VectorSignature, overload_signatures = VectorSignature::new());
        rt::scoped!(
            VectorGenericCallablePtrPairAllocator,
            inapplicable_generics = VectorGenericCallablePtrPairAllocator::new()
        );
        for declarable in rt::values(
            VectorMethod::begin_const(declaration_container).__i,
            VectorMethod::end_const(declaration_container).__i,
        ) {
            let generic: *mut GenericCallable = GenericCallable::dynamic_cast(declarable as *mut Declarable);
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(Self::infer_specialization_types(
                    inference,
                    this,
                    generic,
                    specialization_types,
                    parameter_types
                ));
                let _inference = rt::guard(inference);
                if TypeArgumentInference::has_failed(inference) {
                    {
                        rt::temp!(t, PairGenericCallable);
                        VectorGenericCallablePtrPairAllocator::push_back_move_move_8(&raw mut inapplicable_generics, {
                            make_pair_ref::<*mut GenericCallable, basic_string<i8>, *const basic_string<i8>>(
                                t.p(),
                                generic,
                                TypeArgumentInference::get_failure_reason(inference),
                            );
                            t.live()
                        });
                    }
                    continue;
                }
                VectorDeclarablePtrAllocator::push_back_move_move_5(&raw mut overloads, generic as *mut Declarable);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::temp!(t_2, Signature);
                    VectorSignature::push_back_move_move_10(&raw mut overload_signatures, {
                        rt::ok!(DeclarationVisitor::make_specialized_signature(t_2.p(), {
                            let v = t.p();
                            (*v).generic = generic;
                            TypeArgumentInference::get_result(&raw mut (*v).specialized_types, inference);
                            t.live()
                        }));
                        t_2.live()
                    });
                }
            } else {
                let callable: *mut Callable = Callable::dynamic_cast(declarable as *mut Declarable);
                if !callable.is_null() {
                    VectorDeclarablePtrAllocator::push_back_move_move_5(
                        &raw mut overloads,
                        callable as *mut Declarable,
                    );
                    VectorSignature::push_back_9(&raw mut overload_signatures, Callable::signature(callable));
                }
            }
        }
        // Indices of candidates in overloads/overload_signatures.
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, candidates = VectorElementOfImplCorpusTypeAllocator::new());
        {
            let mut i: usize = 0;
            while i < VectorDeclarablePtrAllocator::size(&raw const overloads) {
                let signature = VectorSignature::index(&raw mut overload_signatures, i) as *const Signature;
                if rt::ok!(is_compatible_signature(
                    signature,
                    parameter_types,
                    VectorLocalLabelBindingPtrAllocator::size(labels)
                )) {
                    VectorElementOfImplCorpusTypeAllocator::push_back_usize(&raw mut candidates, i);
                }
                i = i.wrapping_add(1);
            }
        }
        if VectorDeclarablePtrAllocator::empty(&raw const overloads)
            && VectorGenericCallablePtrPairAllocator::empty(&raw const inapplicable_generics)
        {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            print_qualified_name(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"no matching declaration found for ".as_ptr(),
                ),
                name,
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        } else if VectorElementOfImplCorpusTypeAllocator::empty(&raw const candidates) {
            if silence_errors {
                return std::ptr::null_mut::<Callable>();
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, VectorGenericCallablePtrPairAllocator);
                rt::ok!(fail_callable_lookup(
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"cannot find suitable callable with name".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    name,
                    parameter_types,
                    labels,
                    &raw const overload_signatures,
                    {
                        VectorGenericCallablePtrPairAllocator::construct_copy_3(
                            t_2.p(),
                            &raw const inapplicable_generics,
                        );
                        t_2.live()
                    }
                ));
            }
        }
        let is_better_candidate =
            LookupCallableClosureMethod { overload_signatures: &raw mut overload_signatures, parameter_types };
        let best = *rt::ok!(min_element::<LookupCallableClosureMethod>(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut candidates),
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut candidates),
            is_better_candidate
        ))
        .deref();
        // This check is contained in libstdc++'s std::min_element.
        for candidate in rt::values(
            VectorElementOfImplCorpusTypeAllocator::begin(&raw mut candidates).__i,
            VectorElementOfImplCorpusTypeAllocator::end(&raw mut candidates).__i,
        ) {
            if candidate != best
                && !rt::ok!(LookupCallableClosureMethod::call(&raw const is_better_candidate, best, candidate))
            {
                rt::scoped!(VectorSignature, candidate_signatures = VectorSignature::new());
                VectorSignature::reserve_12(
                    &raw mut candidate_signatures,
                    VectorElementOfImplCorpusTypeAllocator::size(&raw const candidates),
                );
                for i in rt::values(
                    VectorElementOfImplCorpusTypeAllocator::begin(&raw mut candidates).__i,
                    VectorElementOfImplCorpusTypeAllocator::end(&raw mut candidates).__i,
                ) {
                    VectorSignature::push_back_9(
                        &raw mut candidate_signatures,
                        VectorSignature::index(&raw mut overload_signatures, i),
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, VectorGenericCallablePtrPairAllocator);
                    rt::ok!(fail_callable_lookup(
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"ambiguous callable ".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        name,
                        parameter_types,
                        labels,
                        &raw const candidate_signatures,
                        {
                            VectorGenericCallablePtrPairAllocator::construct_copy_3(
                                t_2.p(),
                                &raw const inapplicable_generics,
                            );
                            t_2.live()
                        }
                    ));
                }
            }
        }
        let result: *mut Callable = {
            let generic: *mut GenericCallable =
                GenericCallable::dynamic_cast(*VectorDeclarablePtrAllocator::index(&raw mut overloads, best));
            if !generic.is_null() {
                rt::local!(inference, TypeArgumentInference);
                rt::ok!(Self::infer_specialization_types(
                    inference,
                    this,
                    generic,
                    specialization_types,
                    parameter_types
                ));
                let _inference = rt::guard(inference);
                {
                    rt::temp!(t, SpecializationKey<GenericCallable>);
                    rt::ok!(get_or_create_specialization({
                        let v = t.p();
                        (*v).generic = generic;
                        TypeArgumentInference::get_result(&raw mut (*v).specialized_types, inference);
                        t.live()
                    }))
                }
            } else {
                Callable::cast(*VectorDeclarablePtrAllocator::index(&raw mut overloads, best))
            }
        };
        let caller_size: usize = VectorTypePtrAllocator::size(parameter_types);
        let callee_size: usize = VectorTypePtrAllocator::size(Signature::types(Callable::signature(result)))
            .wrapping_sub((*Callable::signature(result)).implicit_count);
        if caller_size != callee_size && !(*Callable::signature(result)).parameter_types.var_args {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                rt::ok!(print_callable(
                                    print_str(
                                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"parameter count mismatch calling ".as_ptr()
                                    ),
                                    result
                                )),
                                c" - expected ".as_ptr(),
                            ),
                            {
                                to_string_usize(t.p(), callee_size);
                                t.live()
                            },
                        ),
                        c", found ".as_ptr(),
                    ),
                    {
                        to_string_usize(t_2.p(), caller_size);
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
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
    pub overload_signatures: *mut VectorSignature,
    pub parameter_types: *const VectorTypePtrAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupCallableClosureDeclarable {
    pub overload_signatures: *mut VectorSignature,
    pub types: *const VectorTypePtrAllocator,
}

impl LookupCallableClosureDeclarable {
    #[inline]
    pub unsafe fn call(this: *const Self, a: usize, b: usize) -> bool {
        rt::temp!(t, VectorTypePtrAllocator);
        rt::temp!(t_2, ParameterDifference);
        rt::temp!(t_4, VectorTypePtrAllocator);
        rt::temp!(t_3, ParameterDifference);
        ParameterDifference::strictly_better_than(
            {
                rt::ok!(ParameterDifference::construct(
                    t_2.p(),
                    {
                        Signature::get_explicit_types(t.p(), VectorSignature::index((*this).overload_signatures, a));
                        t.live()
                    },
                    (*this).types
                ));
                t_2.live()
            },
            {
                rt::ok!(ParameterDifference::construct(
                    t_3.p(),
                    {
                        Signature::get_explicit_types(t_4.p(), VectorSignature::index((*this).overload_signatures, b));
                        t_4.live()
                    },
                    (*this).types
                ));
                t_3.live()
            },
        )
    }
}

impl LookupCallableClosureMethod {
    #[inline]
    pub unsafe fn call(this: *const Self, a: usize, b: usize) -> bool {
        rt::temp!(t, VectorTypePtrAllocator);
        rt::temp!(t_2, ParameterDifference);
        rt::temp!(t_4, VectorTypePtrAllocator);
        rt::temp!(t_3, ParameterDifference);
        ParameterDifference::strictly_better_than(
            {
                rt::ok!(ParameterDifference::construct(
                    t_2.p(),
                    {
                        Signature::get_explicit_types(t.p(), VectorSignature::index((*this).overload_signatures, a));
                        t.live()
                    },
                    (*this).parameter_types
                ));
                t_2.live()
            },
            {
                rt::ok!(ParameterDifference::construct(
                    t_3.p(),
                    {
                        Signature::get_explicit_types(t_4.p(), VectorSignature::index((*this).overload_signatures, b));
                        t_4.live()
                    },
                    (*this).parameter_types
                ));
                t_3.live()
            },
        )
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, a: usize, b: usize) -> bool;
}

impl Call for LookupCallableClosureDeclarable {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: usize, b: usize) -> bool { LookupCallableClosureDeclarable::call(this, a, b) }
}

impl Call for LookupCallableClosureMethod {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: usize, b: usize) -> bool { LookupCallableClosureMethod::call(this, a, b) }
}

impl ImplementationVisitor {
    pub unsafe fn lookup_callable(
        this: *mut Self,
        name: *const QualifiedName,
        declaration_container: *const VectorDeclarablePtrAllocator,
        arguments: *const Arguments,
        specialization_types: *const VectorTypePtrAllocator,
    ) -> *mut Callable {
        rt::temp!(t, VectorTypePtrAllocator);
        rt::ok!(Self::lookup_callable_declaration_container_declarable(
            this,
            name,
            declaration_container,
            {
                VisitResultVector::compute_type_vector(t.p(), &raw const (*arguments).parameters);
                t.live()
            },
            &raw const (*arguments).labels,
            specialization_types,
            false
        ))
    }

    pub unsafe fn lookup_method(
        this: *mut Self,
        name: *const basic_string<i8>,
        receiver_type: *const AggregateType,
        arguments: *const Arguments,
        specialization_types: *const VectorTypePtrAllocator,
    ) -> *mut Method {
        let mut types = rt::room!(VectorTypePtrAllocator);
        VisitResultVector::compute_type_vector(&raw mut types, &raw const (*arguments).parameters);
        let _types = rt::guard(&raw mut types);
        VectorTypePtrAllocator::insert_move_ptr_ptr___wrap_iter(
            &raw mut types,
            __wrap_iter::<*const *const Type>::from_ptr(VectorTypePtrAllocator::begin(&raw mut types)),
            &mut (receiver_type as *const Type),
        );
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, QualifiedName);
            rt::temp!(t_3, VectorMethod);
            Method::cast(rt::ok!(Self::lookup_callable_declaration_container_method(
                this,
                {
                    QualifiedName::construct_with_namespace_qualification(
                        t_4.p(),
                        {
                            *t.p() = VectorStringAllocator::new();
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_copy(t_2.p(), name);
                            t_2.live()
                        },
                    );
                    t_4.live()
                },
                {
                    rt::ok!(AggregateType::methods(t_3.p(), receiver_type, name));
                    t_3.live()
                },
                &raw const types,
                &raw const (*arguments).labels,
                specialization_types,
                false
            )) as *mut Declarable)
        }
    }

    pub unsafe fn get_common_type(this: *mut Self, left: *const Type, right: *const Type) -> *const Type {
        let mut common_type: *const Type = if rt::ok!(is_assignable_from(left, right)) {
            left
        } else if rt::ok!(is_assignable_from(right, left)) {
            right
        } else {
            rt::ok!(TypeOracle::get_union_type_type(left, right))
        };
        common_type = ((**(common_type as *const *const TypeVtable)).non_constexpr_version)(common_type);
        common_type
    }

    pub unsafe fn generate_copy(ret: *mut VisitResult, this: *mut Self, to_copy: *const VisitResult) {
        if VisitResult::is_on_stack(to_copy) {
            VisitResult::construct_with_stack_range(
                ret,
                VisitResult::type_(to_copy),
                rt::ok!(CfgAssembler::peek(
                    Self::assembler(this),
                    *VisitResult::stack_range(to_copy),
                    optional::<*const Type>::from_v(VisitResult::type_(to_copy))
                )),
            );
            return;
        }
        VisitResult::construct_copy(ret, to_copy);
    }

    pub unsafe fn visit_struct_expression(ret: *mut VisitResult, this: *mut Self, expr: *mut StructExpression) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(this));
        let initializers = &raw mut (*expr).initializers;
        rt::scoped!(VectorVisitResult, values = VectorVisitResult::new());
        rt::scoped!(VectorTypePtrAllocator, term_argument_types = VectorTypePtrAllocator::new());
        VectorVisitResult::reserve_12(&raw mut values, VectorNameAndExpression::size(initializers));
        VectorTypePtrAllocator::reserve_4(&raw mut term_argument_types, VectorNameAndExpression::size(initializers));
        // Compute values and types of all initializer arguments
        for initializer in
            rt::each(VectorNameAndExpression::begin(initializers).__i, VectorNameAndExpression::end(initializers).__i)
        {
            rt::local!(value, VisitResult);
            rt::ok!(Self::visit_expression(value, this, (*initializer).expression));
            let _value = rt::guard(value);
            VectorVisitResult::push_back_9(&raw mut values, value);
            VectorTypePtrAllocator::push_back_move_move_5(&raw mut term_argument_types, VisitResult::type_(value));
        }
        // Compute and check struct type from given struct name and argument types
        let type_: *const Type =
            rt::ok!(TypeVisitor::compute_type_for_struct_expression((*expr).type_, &raw const term_argument_types));
        let struct_type: *const StructType = StructType::dynamic_cast_2(type_ as *const TypeBase);
        if !struct_type.is_null() {
            rt::ok!(Self::check_initializers_wellformed(
                this,
                AggregateType::name(struct_type as *const AggregateType),
                rt::ok!(AggregateType::fields(struct_type as *const AggregateType)),
                initializers,
                false
            ));
            // Implicitly convert values and thereby build the struct on the stack
            let mut struct_range: StackRange = CfgAssembler::top_range(Self::assembler(this), 0);
            let fields: *const VectorField = rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
            let mut i: usize = 0;
            while i < VectorVisitResult::size(&raw const values) {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    rt::ok!(Self::generate_implicit_convert(
                        t_2.p(),
                        this,
                        (*VectorField::index_const(fields, i)).name_and_type.type_,
                        {
                            VisitResult::construct_copy(t.p(), VectorVisitResult::index(&raw mut values, i));
                            t.live()
                        }
                    ));
                    let a = t_2.live();
                    VisitResult::assign_move(VectorVisitResult::index(&raw mut values, i), a);
                }
                StackRange::extend(
                    &raw mut struct_range,
                    *VisitResult::stack_range(VectorVisitResult::index(&raw mut values, i)),
                );
                i += 1;
            }
            {
                rt::temp!(t, VisitResult);
                rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut stack_scope, {
                    VisitResult::construct_with_stack_range(t.p(), struct_type as *const Type, struct_range);
                    t.live()
                }));
            }
        } else {
            let bitfield_struct_type: *const BitFieldStructType = BitFieldStructType::cast(type_ as *const TypeBase);
            // Create a zero and cast it to the desired bitfield struct type.
            rt::local!(result, VisitResult);
            {
                rt::temp!(t, basic_string<i8>);
                VisitResult::construct(result, rt::ok!(TypeOracle::get_const_int32_type()), {
                    <basic_string<i8>>::construct_with_s(t.p(), c"0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            let _result = rt::guard(result);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                VisitResult::assign_move(result, {
                    rt::ok!(Self::generate_implicit_convert(t_2.p(), this, rt::ok!(TypeOracle::get_int32_type()), {
                        VisitResult::construct_copy(t.p(), result);
                        t.live()
                    }));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, [VisitResult; 1]);
                rt::temp!(t_3, Arguments);
                rt::temp!(t_4, VectorTypePtrAllocator);
                rt::temp!(t_5, VisitResult);
                VisitResult::assign_move(result, {
                    rt::ok!(Self::generate_call(
                        t_5.p(),
                        this,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Unsigned".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            {
                                let v = t_3.p();
                                VisitResultVector::construct(
                                    &raw mut (*v).parameters,
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            let a = t_2.p() as *mut VisitResult;
                                            VisitResult::construct_copy(a, result);
                                            t_2.live()
                                        } as *const VisitResult,
                                        __size: 1,
                                    },
                                );

                                (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                            }
                            t_3.live()
                        },
                        {
                            *t_4.p() = VectorTypePtrAllocator::new();
                            t_4.live()
                        },
                        false
                    ));
                    t_5.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, [VisitResult; 1]);
                rt::temp!(t_3, Arguments);
                let mut t_4 = rt::room!([*const Type; 1]);
                rt::temp!(t_5, VectorTypePtrAllocator);
                rt::temp!(t_6, VisitResult);
                VisitResult::assign_move(result, {
                    rt::ok!(Self::generate_call(
                        t_6.p(),
                        this,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"%RawDownCast".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            {
                                let v = t_3.p();
                                VisitResultVector::construct(
                                    &raw mut (*v).parameters,
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            let a = t_2.p() as *mut VisitResult;
                                            VisitResult::construct_copy(a, result);
                                            t_2.live()
                                        } as *const VisitResult,
                                        __size: 1,
                                    },
                                );

                                (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                            }
                            t_3.live()
                        },
                        {
                            VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                t_5.p(),
                                initializer_list::<*const Type> {
                                    __begin: {
                                        t_4 = [bitfield_struct_type as *const Type];
                                        &raw const t_4
                                    } as *const *const Type,
                                    __size: 1,
                                },
                            );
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
            while i < VectorVisitResult::size(&raw const values) {
                {
                    rt::local!(position_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                        position_scope,
                        &raw mut (*(*VectorNameAndExpression::index(initializers, i)).name).base.pos,
                    );
                    let _position_scope = rt::guard(position_scope);
                    let field: *const BitField = rt::ok!(BitFieldStructType::lookup_field(
                        bitfield_struct_type,
                        &raw const (*(*VectorNameAndExpression::index(initializers, i)).name).value
                    ));
                    let mask: usize = (!0usize)
                        .wrapping_shr(64i32.wrapping_sub((*field).num_bits) as u32)
                        .wrapping_shl((*field).offset as u32);
                    if (initialized_bits & mask) != 0 {
                        {
                            report_error_i8_4::<35, *mut basic_string<i8>, *mut basic_string<i8>>(
                                rt::literal(b"Overlapping bitfield initializer: \0"),
                                &raw mut (*(*VectorNameAndExpression::index(initializers, i)).name).value,
                            );
                            return rt::nothing();
                        };
                    }
                    initialized_bits |= mask;
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        rt::ok!(Self::generate_implicit_convert(t_2.p(), this, (*field).name_and_type.type_, {
                            VisitResult::construct_copy(t.p(), VectorVisitResult::index(&raw mut values, i));
                            t.live()
                        }));
                        let a = t_2.live();
                        VisitResult::assign_move(VectorVisitResult::index(&raw mut values, i), a);
                    }
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        rt::temp!(t_3, VisitResult);
                        VisitResult::assign_move(result, {
                            rt::ok!(Self::generate_set_bit_field(
                                t_3.p(),
                                this,
                                bitfield_struct_type as *const Type,
                                field,
                                {
                                    VisitResult::construct_copy(t.p(), result);
                                    t.live()
                                },
                                {
                                    VisitResult::construct_copy(t_2.p(), VectorVisitResult::index(&raw mut values, i));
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
                rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut stack_scope, {
                    VisitResult::construct_copy(t.p(), result);
                    t.live()
                }));
            }
        }
    }

    pub unsafe fn generate_set_bit_field(
        ret: *mut VisitResult,
        this: *mut Self,
        bitfield_struct_type: *const Type,
        bitfield: *const BitField,
        bitfield_struct: *mut VisitResult,
        value: *mut VisitResult,
        starts_as_zero: bool,
    ) {
        {
            rt::temp!(t, VisitResult);
            rt::ok!(Self::generate_copy(t.p(), this, bitfield_struct));
            t.live();
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(Self::generate_copy(t.p(), this, value));
            t.live();
        }
        {
            rt::temp!(t, BitField);
            rt::temp!(t_2, StoreBitFieldInstruction);
            rt::temp!(t_3, Instruction);
            rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                *t_3.p() = Instruction::new_2::<StoreBitFieldInstruction>({
                    StoreBitFieldInstruction::construct(
                        t_2.p(),
                        bitfield_struct_type,
                        {
                            BitField::construct_copy(t.p(), bitfield);
                            t.live()
                        },
                        starts_as_zero,
                    );
                    t_2.live()
                });
                t_3.live()
            }));
        }
        VisitResult::construct_with_stack_range(
            ret,
            bitfield_struct_type,
            CfgAssembler::top_range(Self::assembler(this), 1),
        );
    }

    pub unsafe fn get_location_reference(ret: *mut LocationReference, this: *mut Self, location: *mut Expression) {
        match (*location).base.kind {
            AstNodeKind::IdentifierExpression => {
                rt::ok!(Self::get_location_reference_identifier_expression(
                    ret,
                    this,
                    location as *mut IdentifierExpression
                ));
            }
            AstNodeKind::FieldAccessExpression => {
                rt::ok!(Self::get_location_reference_field_access_expression(
                    ret,
                    this,
                    location as *mut FieldAccessExpression
                ));
            }
            AstNodeKind::ElementAccessExpression => {
                rt::ok!(Self::get_location_reference_element_access_expression(
                    ret,
                    this,
                    location as *mut ElementAccessExpression
                ));
            }
            AstNodeKind::DereferenceExpression => {
                rt::ok!(Self::get_location_reference_dereference_expression(
                    ret,
                    this,
                    location as *mut DereferenceExpression
                ));
            }
            _ => {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, basic_string<i8>);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        rt::ok!(Self::visit_expression(t.p(), this, location));
                        t.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"expression".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                );
            }
        }
    }

    pub unsafe fn get_location_reference_field_access_expression(
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut FieldAccessExpression,
    ) {
        {
            rt::temp!(t, LocationReference);
            rt::ok!(Self::generate_field_access(
                ret,
                this,
                {
                    rt::ok!(Self::get_location_reference(t.p(), this, (*expr).object));
                    t.live()
                },
                &raw const (*(*expr).field).value,
                false,
                optional::<SourcePosition>::from_v_5(&raw mut (*(*expr).field).base.pos)
            ));
        }
    }

    pub unsafe fn generate_field_access(
        ret: *mut LocationReference,
        this: *mut Self,
        reference: *mut LocationReference,
        fieldname: *const basic_string<i8>,
        ignore_stuct_field_constness: bool,
        mut pos: optional<SourcePosition>,
    ) {
        if LocationReference::is_variable_access(reference)
            && Type::struct_supertype(VisitResult::type_(LocationReference::variable(reference))).to_bool()
        {
            let type_ = *optional::<*const StructType>::deref_mut_3(&mut Type::struct_supertype(VisitResult::type_(
                LocationReference::variable(reference),
            )));
            let field: *const Field = rt::ok!(AggregateType::lookup_field(type_ as *const AggregateType, fieldname));
            if GlobalContext::collect_language_server_data()
                && OptionalStorageBaseSourcePosition::has_value_3(&raw const pos.base.base.base.base.base)
            {
                LanguageServerData::add_definition(
                    *optional::<SourcePosition>::deref_mut_2(&raw mut pos),
                    (*field).pos,
                );
            }
            if GlobalContext::collect_kythe_data()
                && OptionalStorageBaseSourcePosition::has_value_3(&raw const pos.base.base.base.base.base)
            {
                KytheData::add_class_field_use(*optional::<SourcePosition>::deref_mut_2(&raw mut pos), field);
            }
            if (*field).const_qualified {
                rt::local!(t_value, VisitResult);
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(project_struct_field(
                        t_value,
                        {
                            VisitResult::construct_copy(t.p(), LocationReference::variable(reference));
                            t.live()
                        },
                        fieldname
                    ));
                }
                let _t_value = rt::guard(t_value);
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    LocationReference::temporary_with_temporary(
                        ret,
                        {
                            VisitResult::construct_copy(t.p(), t_value);
                            t.live()
                        },
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str(
                                        t_2.p(),
                                        c"for constant field '".as_ptr(),
                                        &raw const (*field).name_and_type.name,
                                    );
                                    t_2.live()
                                },
                                c"'".as_ptr(),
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
                                    VisitResult::construct_copy(t.p(), LocationReference::variable(reference));
                                    t.live()
                                },
                                fieldname
                            ));
                            t_2.live()
                        },
                        optional::<*mut Binding<LocalValue>>::from_nullopt_t_nullopt_t_3(NULLOPT),
                    );
                }
                return;
            }
        }
        if LocationReference::is_temporary(reference)
            && Type::struct_supertype(VisitResult::type_(LocationReference::temporary(reference))).to_bool()
        {
            if GlobalContext::collect_language_server_data()
                && OptionalStorageBaseSourcePosition::has_value_3(&raw const pos.base.base.base.base.base)
            {
                let type_ = *optional::<*const StructType>::deref_mut_3(&mut Type::struct_supertype(
                    VisitResult::type_(LocationReference::temporary(reference)),
                ));
                let field: *const Field =
                    rt::ok!(AggregateType::lookup_field(type_ as *const AggregateType, fieldname));
                LanguageServerData::add_definition(
                    *optional::<SourcePosition>::deref_mut_2(&raw mut pos),
                    (*field).pos,
                );
            }
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::temp!(t_3, basic_string<i8>);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        rt::ok!(project_struct_field(
                            t_2.p(),
                            {
                                VisitResult::construct_copy(t.p(), LocationReference::temporary(reference));
                                t.live()
                            },
                            fieldname
                        ));
                        t_2.live()
                    },
                    {
                        <basic_string<i8>>::construct_copy(
                            t_3.p(),
                            LocationReference::temporary_description(reference),
                        );
                        t_3.live()
                    },
                );
            }
            return;
        }
        let mut referenced_type: optional<*const Type> = rt::ok!(LocationReference::referenced_type(reference));
        if referenced_type.to_bool() {
            if TypeBase::is_bit_field_struct_type(
                *optional::<*const Type>::deref_mut(&raw mut referenced_type) as *const TypeBase
            ) {
                let bitfield_struct: *const BitFieldStructType = BitFieldStructType::cast(
                    *optional::<*const Type>::deref_mut(&raw mut referenced_type) as *const TypeBase,
                );
                let field: *const BitField = rt::ok!(BitFieldStructType::lookup_field(bitfield_struct, fieldname));
                {
                    rt::temp!(t, BitField);
                    LocationReference::bit_field_access(ret, reference, {
                        BitField::construct_copy(t.p(), field);
                        t.live()
                    });
                }
                return;
            }
            let type_wrapped_in_smi: optional<*const Type> = Type::match_unary_generic(
                *optional::<*const Type>::deref_mut(&raw mut referenced_type),
                rt::ok!(TypeOracle::get_smi_tagged_generic()),
            );
            if type_wrapped_in_smi.to_bool() {
                let bitfield_struct: *const BitFieldStructType = BitFieldStructType::dynamic_cast(
                    *optional::<*const Type>::deref(&raw const type_wrapped_in_smi) as *const TypeBase,
                );
                if bitfield_struct.is_null() {
                    {
                        report_error_5::<[i8; 131], Type>(rt::literal(b"When a value of type SmiTagged<T> is used in a field access expression, T is expected to be a bitfield struct type. Instead, T is \0"), *optional::<*const Type>::deref(&raw const type_wrapped_in_smi));
                        return rt::nothing();
                    };
                }
                let field: *const BitField = rt::ok!(BitFieldStructType::lookup_field(bitfield_struct, fieldname));
                {
                    rt::temp!(t, BitField);
                    LocationReference::bit_field_access(ret, reference, {
                        BitField::construct_copy(t.p(), field);
                        t.live()
                    });
                }
                return;
            }
        }
        if LocationReference::is_heap_reference(reference) {
            rt::local!(ref_, VisitResult);
            VisitResult::construct_copy(ref_, LocationReference::heap_reference(reference));
            let _ref = rt::guard(ref_);
            let mut is_const = false;
            let mut generic_type: optional<*const Type> =
                rt::ok!(TypeOracle::match_reference_generic(VisitResult::type_(ref_), &raw mut is_const));
            if !generic_type.to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error_i8_4::<115, *mut basic_string<i8>, basic_string<i8>>(rt::literal(b"Left-hand side of field access expression is marked as a reference but is not of type Reference<...>. Found type: \0"), {
                        rt::ok!(Type::to_string(t.p(), VisitResult::type_(ref_)));
                        t.live()
                    });
                        return rt::nothing();
                    }
                }
            }
            let mut struct_type: optional<*const StructType> =
                Type::struct_supertype(*optional::<*const Type>::deref_mut(&raw mut generic_type));
            if struct_type.to_bool() {
                let field: *const Field = rt::ok!(AggregateType::lookup_field(
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType,
                    fieldname
                ));
                // Update the Reference's type to refer to the field type within the
                // struct.
                VisitResult::set_type(
                    ref_,
                    rt::ok!(TypeOracle::get_reference_type(
                        (*field).name_and_type.type_,
                        is_const || ((*field).const_qualified && !ignore_stuct_field_constness)
                    )),
                );
                if !(*field).offset.base.base.base.base.base.has_value() {
                    {
                        rt::temp!(t, MessageBuilder);
                        {
                            MessageBuilder::throw({
                                error::<*const [i8; 36], *const [i8; 36]>(
                                    t.p(),
                                    rt::literal(b"accessing field with unknown offset\0"),
                                );
                                t.live()
                            });
                            return rt::nothing();
                        }
                    }
                }
                if *optional::<usize>::deref(&raw const (*field).offset) != 0 {
                    // Copy the Reference struct up the stack and update the new copy's
                    // |offset| value to point to the struct field.
                    rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
                    {
                        rt::temp!(t, VisitResult);
                        VisitResult::assign_move(ref_, {
                            rt::ok!(Self::generate_copy(t.p(), this, ref_));
                            t.live()
                        });
                    }
                    rt::local!(ref_offset, VisitResult);
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::ok!(project_struct_field(
                            ref_offset,
                            {
                                VisitResult::construct_copy(t.p(), ref_);
                                t.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_2.p(),
                                    c"offset".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            }
                        ));
                    }
                    let _ref_offset = rt::guard(ref_offset);
                    rt::local!(struct_offset, VisitResult);
                    {
                        rt::temp!(t, basic_string<i8>);
                        VisitResult::construct(
                            struct_offset,
                            {
                                let object = rt::ok!(TypeOracle::get_int_ptr_type());
                                ((**(object as *const *const TypeVtable)).constexpr_version)(object)
                            },
                            {
                                to_string_usize(t.p(), *optional::<usize>::deref(&raw const (*field).offset));
                                t.live()
                            },
                        );
                    }
                    let _struct_offset = rt::guard(struct_offset);
                    let mut updated_offset = rt::room!(VisitResult);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, [VisitResult; 2]);
                        rt::temp!(t_3, Arguments);
                        rt::temp!(t_4, VectorTypePtrAllocator);
                        rt::ok!(Self::generate_call(
                            &raw mut updated_offset,
                            this,
                            {
                                <basic_string<i8>>::construct_with_s(t.p(), c"+".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                {
                                    let v = t_3.p();
                                    VisitResultVector::construct(
                                        &raw mut (*v).parameters,
                                        initializer_list::<VisitResult> {
                                            __begin: {
                                                {
                                                    let a = t_2.p() as *mut VisitResult;
                                                    VisitResult::construct_copy(a, ref_offset);

                                                    VisitResult::construct_copy(a.add(1), struct_offset);
                                                }
                                                t_2.live()
                                            }
                                                as *const VisitResult,
                                            __size: 2,
                                        },
                                    );

                                    (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                                }
                                t_3.live()
                            },
                            {
                                *t_4.p() = VectorTypePtrAllocator::new();
                                t_4.live()
                            },
                            false
                        ));
                    }
                    let _updated_offset = rt::guard(&raw mut updated_offset);
                    rt::ok!(CfgAssembler::poke(
                        Self::assembler(this),
                        *VisitResult::stack_range(ref_offset),
                        *VisitResult::stack_range(&raw const updated_offset),
                        optional::<*const Type>::from_v(VisitResult::type_(ref_offset))
                    ));
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        VisitResult::assign_move(ref_, {
                            rt::ok!(ImplementationVisitorStackScope::yield_(t_2.p(), &raw mut scope, {
                                VisitResult::construct_copy(t.p(), ref_);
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
                            VisitResult::construct_copy(t.p(), ref_);
                            t.live()
                        },
                        FieldSynchronization::None,
                    );
                }
                return;
            }
        }
        rt::local!(object_result, VisitResult);
        rt::ok!(Self::generate_fetch_from_location(object_result, this, reference));
        let _object_result = rt::guard(object_result);
        let mut class_type: optional<*const ClassType> = Type::class_supertype(VisitResult::type_(object_result));
        if class_type.to_bool() {
            // This is a hack to distinguish the situation where we want to use
            // overloaded field accessors from when we want to create a reference.
            let has_explicit_overloads: bool = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, QualifiedName);
                let mut t_3 = rt::room!([*const Type; 1]);
                rt::temp!(t_4, VectorTypePtrAllocator);
                rt::ok!(Self::test_lookup_callable(
                    this,
                    {
                        QualifiedName::construct(t_2.p(), {
                            add_str(t.p(), c".".as_ptr(), fieldname);
                            t.live()
                        });
                        t_2.live()
                    },
                    {
                        VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                            t_4.p(),
                            initializer_list::<*const Type> {
                                __begin: {
                                    t_3 = [VisitResult::type_(object_result)];
                                    &raw const t_3
                                } as *const *const Type,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    }
                ))
            };
            if rt::ok!(AggregateType::has_field(
                *optional::<*const ClassType>::deref_mut(&raw mut class_type) as *const AggregateType,
                fieldname
            )) && !has_explicit_overloads
            {
                let field: *const Field = rt::ok!(AggregateType::lookup_field(
                    *optional::<*const ClassType>::deref_mut(&raw mut class_type) as *const AggregateType,
                    fieldname
                ));
                if GlobalContext::collect_language_server_data()
                    && OptionalStorageBaseSourcePosition::has_value_3(&raw const pos.base.base.base.base.base)
                {
                    LanguageServerData::add_definition(
                        *optional::<SourcePosition>::deref_mut_2(&raw mut pos),
                        (*field).pos,
                    );
                }
                if GlobalContext::collect_kythe_data() {
                    KytheData::add_class_field_use(*optional::<SourcePosition>::deref_mut_2(&raw mut pos), field);
                }
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(Self::generate_field_reference(
                        ret,
                        this,
                        {
                            VisitResult::construct_copy(t.p(), object_result);
                            t.live()
                        },
                        field,
                        *optional::<*const ClassType>::deref_mut(&raw mut class_type),
                        false
                    ));
                }
                return;
            }
        }
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, basic_string<i8>);
            LocationReference::field_access(
                ret,
                {
                    VisitResult::construct_copy(t.p(), object_result);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), fieldname);
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn get_location_reference_element_access_expression(
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut ElementAccessExpression,
    ) {
        rt::local!(reference, LocationReference);
        rt::ok!(Self::get_location_reference(reference, this, (*expr).array));
        let _reference = rt::guard(reference);
        rt::local!(index, VisitResult);
        rt::ok!(Self::visit_expression(index, this, (*expr).index));
        let _index = rt::guard(index);
        if LocationReference::is_heap_slice(reference) {
            {
                rt::temp!(t, LocationReference);
                rt::temp!(t_2, VisitResult);
                rt::ok!(Self::generate_reference_to_item_in_heap_slice(
                    ret,
                    this,
                    {
                        LocationReference::construct_copy(t.p(), reference);
                        t.live()
                    },
                    {
                        VisitResult::construct_copy(t_2.p(), index);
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
                        rt::ok!(Self::generate_fetch_from_location(t.p(), this, reference));
                        t.live()
                    },
                    {
                        VisitResult::construct_copy(t_2.p(), index);
                        t_2.live()
                    },
                );
            }
        }
    }

    pub unsafe fn generate_reference_to_item_in_heap_slice(
        ret: *mut LocationReference,
        this: *mut Self,
        slice: *mut LocationReference,
        index: *mut VisitResult,
    ) {
        let mut arguments = rt::room!(Arguments);
        {
            rt::temp!(t, [VisitResult; 1]);
            {
                VisitResultVector::construct(
                    &raw mut arguments.parameters,
                    initializer_list::<VisitResult> {
                        __begin: {
                            let a = t.p() as *mut VisitResult;
                            VisitResult::construct_copy(a, index);
                            t.live()
                        } as *const VisitResult,
                        __size: 1,
                    },
                );

                arguments.labels = VectorLocalLabelBindingPtrAllocator::new();
            }
        }
        let _arguments = rt::guard(&raw mut arguments);
        let slice_type = *optional::<*const StructType>::deref_mut_3(&mut Type::struct_supertype(VisitResult::type_(
            LocationReference::heap_slice(slice),
        )));
        let method: *mut Method = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorTypePtrAllocator);
            rt::ok!(Self::lookup_method(
                this,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"AtIndex".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                slice_type as *const AggregateType,
                &raw const arguments,
                {
                    *t_2.p() = VectorTypePtrAllocator::new();
                    t_2.live()
                }
            ))
        };
        // The reference has to be treated like a normal value when calling methods
        // on the underlying slice implementation.
        rt::local!(slice_value, LocationReference);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, basic_string<i8>);
            LocationReference::temporary_with_temporary(
                slice_value,
                {
                    VisitResult::construct_copy(t.p(), LocationReference::get_visit_result(slice));
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"slice as value".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
        let _slice_value = rt::guard(slice_value);
        {
            rt::temp!(t, optional_2<LocationReference, OptionalMoveBaseLocationReference>);
            rt::temp!(t_2, Arguments);
            rt::temp!(t_3, VectorTypePtrAllocator);
            rt::temp!(t_4, VisitResult);
            LocationReference::heap_reference_with_heap_reference(
                ret,
                {
                    rt::ok!(Self::generate_call_callable(
                        t_4.p(),
                        this,
                        method as *mut Callable,
                        {
                            optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_from_v(
                                t.p(),
                                slice_value,
                            );
                            t.live()
                        },
                        {
                            Arguments::construct_copy(t_2.p(), &raw const arguments);
                            t_2.live()
                        },
                        {
                            *t_3.p() = VectorTypePtrAllocator::new();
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
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut IdentifierExpression,
    ) {
        if VectorStringAllocator::empty(&raw const (*expr).namespace_qualification) {
            let mut value: optional<*mut Binding<LocalValue>> =
                rt::ok!(Self::try_lookup_local_value(this, &raw const (*(*expr).name).value));
            if value.to_bool() {
                if GlobalContext::collect_language_server_data() {
                    LanguageServerData::add_definition(
                        (*(*expr).name).base.pos,
                        Binding::<LocalValue>::declaration_position(*optional::<*mut Binding<LocalValue>>::deref_mut(
                            &raw mut value,
                        )),
                    );
                }
                if GlobalContext::collect_kythe_data() {
                    if !IdentifierExpression::is_this(expr) {
                        KytheData::add_binding_use(
                            (*(*expr).name).base.pos,
                            *optional::<*mut Binding<LocalValue>>::deref_mut(&raw mut value),
                        );
                    }
                }
                if !VectorTypeExpression::empty(&raw const (*expr).generic_arguments) {
                    {
                        report_error_i8_4::<46, *mut *mut Identifier, *mut *mut Identifier>(
                            rt::literal(b"cannot have generic parameters on local name \0"),
                            &raw mut (*expr).name,
                        );
                        return rt::nothing();
                    };
                }
                rt::ok!(LocalValue::get_location_reference(
                    ret,
                    *optional::<*mut Binding<LocalValue>>::deref_mut(&raw mut value) as *mut LocalValue,
                    *optional::<*mut Binding<LocalValue>>::deref_mut(&raw mut value)
                ));
                return;
            }
        }
        if IdentifierExpression::is_this(expr) {
            {
                report_error::<*const [i8; 27], *const [i8; 27]>(rt::literal(b"\"this\" cannot be qualified\0"));
                return rt::nothing();
            };
        }
        rt::local!(name, QualifiedName);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            QualifiedName::construct_with_namespace_qualification(
                name,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*expr).namespace_qualification);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*expr).name).value);
                    t_2.live()
                },
            );
        }
        let _name = rt::guard(name);
        let mut builtin: optional<*mut Builtin> = rt::ok!(Declarations::try_lookup_builtin(name));
        if builtin.to_bool() {
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::add_definition(
                    (*(*expr).name).base.pos,
                    Declarable::position(*optional::<*mut Builtin>::deref_mut(&raw mut builtin) as *const Declarable),
                );
            }
            // TODO(v8:12261): Consider collecting KytheData here.
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, basic_string<i8>);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        rt::ok!(Self::get_builtin_code(
                            t.p(),
                            this,
                            *optional::<*mut Builtin>::deref_mut(&raw mut builtin)
                        ));
                        t.live()
                    },
                    {
                        add_str(t_2.p(), c"builtin ".as_ptr(), &raw const (*(*expr).name).value);
                        t_2.live()
                    },
                );
            }
            return;
        }
        if !VectorTypeExpression::empty(&raw const (*expr).generic_arguments) {
            let generic: *mut GenericCallable = rt::ok!(Declarations::lookup_unique_generic(name));
            let specialization: *mut Callable = {
                rt::temp!(t, SpecializationKey<GenericCallable>);
                rt::ok!(get_or_create_specialization({
                    let v = t.p();
                    (*v).generic = generic;
                    rt::ok!(TypeVisitor::compute_type_vector(
                        &raw mut (*v).specialized_types,
                        &raw const (*expr).generic_arguments
                    ));
                    t.live()
                }))
            };
            let mut builtin: *mut Builtin = Builtin::dynamic_cast(specialization as *mut Declarable);
            if !builtin.is_null() {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, basic_string<i8>);
                    LocationReference::temporary_with_temporary(
                        ret,
                        {
                            rt::ok!(Self::get_builtin_code(t.p(), this, builtin));
                            t.live()
                        },
                        {
                            add_str(t_2.p(), c"builtin ".as_ptr(), &raw const (*(*expr).name).value);
                            t_2.live()
                        },
                    );
                }
                return;
            } else {
                {
                    report_error_i8_4::<48, *const basic_string<i8>, *const basic_string<i8>>(
                        rt::literal(b"cannot create function pointer for non-builtin \0"),
                        GenericDeclarableVtable::<*mut Callable, *mut GenericCallableDeclaration>::name(
                            generic as *const GenericDeclarableVtable<*mut Callable, *mut GenericCallableDeclaration>,
                        ),
                    );
                    return rt::nothing();
                };
            }
        }
        let mut value: *mut Value = rt::ok!(Declarations::lookup_value(name));
        check!(
            Declarable::position(value as *const Declarable).source.is_valid(),
            c"value->Position().source.IsValid()"
        );
        let stream = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
        if !stream.is_null() {
            SetSourceId::insert_move_source_id(
                &raw mut (*stream).required_builtin_includes,
                &mut Declarable::position(value as *const Declarable).source,
            );
        }
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition((*(*expr).name).base.pos, (*Value::name(value)).base.pos);
        }
        let constant: *mut NamespaceConstant = NamespaceConstant::dynamic_cast(value as *mut Declarable);
        if !constant.is_null() {
            if GlobalContext::collect_kythe_data() {
                KytheData::add_constant_use((*(*expr).name).base.pos, constant as *const Value);
            }
            let object = Value::type_(constant as *const Value);
            if ((**(object as *const *const TypeVtable)).is_constexpr)(object) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_3, basic_string<i8>);
                    LocationReference::temporary_with_temporary(
                        ret,
                        {
                            VisitResult::construct(t_2.p(), Value::type_(constant as *const Value), {
                                add_str_string(t.p(), NamespaceConstant::external_name(constant), c"(state_)".as_ptr());
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            add_str(t_3.p(), c"namespace constant ".as_ptr(), &raw const (*(*expr).name).value);
                            t_3.live()
                        },
                    );
                }
                return;
            }
            rt::ok!(CfgAssembler::emit(
                Self::assembler(this),
                &mut rt::scoped(Instruction::new::<NamespaceConstantInstruction>(
                    &mut rt::scoped(NamespaceConstantInstruction::new(constant)).0
                ))
                .0
            ));
            let stack_range: StackRange = CfgAssembler::top_range(
                Self::assembler(this),
                rt::ok!(lowered_slot_count(Value::type_(constant as *const Value))),
            );
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, basic_string<i8>);
                LocationReference::temporary_with_temporary(
                    ret,
                    {
                        VisitResult::construct_with_stack_range(
                            t.p(),
                            Value::type_(constant as *const Value),
                            stack_range,
                        );
                        t.live()
                    },
                    {
                        add_str(t_2.p(), c"namespace constant ".as_ptr(), &raw const (*(*expr).name).value);
                        t_2.live()
                    },
                );
            }
            return;
        }
        let constant: *mut ExternConstant = ExternConstant::cast(value as *mut Declarable);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_constant_use((*(*expr).name).base.pos, constant as *const Value);
        }
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            rt::temp!(t_3, VisitResult);
            rt::temp!(t_4, basic_string<i8>);
            LocationReference::temporary_with_temporary(
                ret,
                {
                    rt::ok!(cpp_constant(
                        t_3.p(),
                        VisitResult::type_({
                            Value::value(t.p(), constant as *const Value);
                            t.live()
                        }),
                        VisitResult::constexpr_value({
                            Value::value(t_2.p(), constant as *const Value);
                            t_2.live()
                        })
                    ));
                    t_3.live()
                },
                {
                    add_str(t_4.p(), c"extern value ".as_ptr(), &raw const (*(*expr).name).value);
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn get_location_reference_dereference_expression(
        ret: *mut LocationReference,
        this: *mut Self,
        expr: *mut DereferenceExpression,
    ) {
        rt::local!(ref_, VisitResult);
        rt::ok!(Self::visit_expression(ref_, this, (*expr).reference));
        let _ref = rt::guard(ref_);
        if !rt::ok!(TypeOracle::match_reference_generic(VisitResult::type_(ref_), std::ptr::null_mut::<bool>()))
            .to_bool()
        {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw({
                        rt::ok!(error_5::<[i8; 63], Type>(
                            t.p(),
                            rt::literal(b"Operator * expects a reference type but found a value of type \0"),
                            VisitResult::type_(ref_)
                        ));
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        {
            rt::temp!(t, VisitResult);
            LocationReference::heap_reference_with_heap_reference(
                ret,
                {
                    VisitResult::construct_copy(t.p(), ref_);
                    t.live()
                },
                FieldSynchronization::None,
            );
        }
    }

    pub unsafe fn generate_fetch_from_location(
        ret: *mut VisitResult,
        this: *mut Self,
        reference: *const LocationReference,
    ) {
        if LocationReference::is_temporary(reference) {
            rt::ok!(Self::generate_copy(ret, this, LocationReference::temporary(reference)));
        } else if LocationReference::is_variable_access(reference) {
            rt::ok!(Self::generate_copy(ret, this, LocationReference::variable(reference)));
            return;
        } else if LocationReference::is_heap_reference(reference) {
            let referenced_type =
                *optional::<*const Type>::deref_mut_3(&mut rt::ok!(LocationReference::referenced_type(reference)));
            if referenced_type == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
                // V8_ENABLE_UNDEFINED_DOUBLE
                {
                    rt::temp!(t, [basic_string<i8>; 1]);
                    rt::temp!(t_2, VectorStringAllocator);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_5, [VisitResult; 1]);
                    rt::temp!(t_6, Arguments);
                    rt::temp!(t_7, VectorTypePtrAllocator);
                    rt::ok!(Self::generate_call_qualified_name(
                        ret,
                        this,
                        {
                            QualifiedName::construct_with_namespace_qualification(
                                t_4.p(),
                                {
                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                        t_2.p(),
                                        initializer_list::<basic_string<i8>> {
                                            __begin: {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            }
                                                as *const basic_string<i8>,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"LoadFloat64OrUndefinedOrHole".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            {
                                let v = t_6.p();
                                VisitResultVector::construct(
                                    &raw mut (*v).parameters,
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            let a = t_5.p() as *mut VisitResult;
                                            VisitResult::construct_copy(
                                                a,
                                                LocationReference::heap_reference(reference),
                                            );
                                            t_5.live()
                                        } as *const VisitResult,
                                        __size: 1,
                                    },
                                );

                                (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                            }
                            t_6.live()
                        },
                        {
                            *t_7.p() = VectorTypePtrAllocator::new();
                            t_7.live()
                        },
                        false
                    ));
                }
                return;
            } else {
                let mut struct_type: optional<*const StructType> = Type::struct_supertype(referenced_type);
                if struct_type.to_bool() {
                    let mut result_range: StackRange = CfgAssembler::top_range(Self::assembler(this), 0);
                    let range: *const VectorField = rt::ok!(AggregateType::fields(
                        *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                    ));
                    for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
                        rt::scoped!(
                            ImplementationVisitorStackScope,
                            scope = ImplementationVisitorStackScope::new(this)
                        );
                        let fieldname = &raw const (*field).name_and_type.name;
                        let mut field_value = rt::room!(VisitResult);
                        {
                            rt::temp!(t, LocationReference);
                            rt::temp!(t_2, LocationReference);
                            rt::temp!(t_3, VisitResult);
                            rt::ok!(ImplementationVisitorStackScope::yield_(&raw mut field_value, &raw mut scope, {
                                rt::ok!(Self::generate_fetch_from_location(t_3.p(), this, {
                                    rt::ok!(Self::generate_field_access(
                                        t_2.p(),
                                        this,
                                        {
                                            LocationReference::construct_copy(t.p(), reference);
                                            t.live()
                                        },
                                        fieldname,
                                        false,
                                        optional::<SourcePosition>::new()
                                    ));
                                    t_2.live()
                                }));
                                t_3.live()
                            }));
                        }
                        let _field_value = rt::guard(&raw mut field_value);
                        StackRange::extend(&raw mut result_range, *VisitResult::stack_range(&raw const field_value));
                    }
                    VisitResult::construct_with_stack_range(ret, referenced_type, result_range);
                    return;
                } else {
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(Self::generate_copy(t.p(), this, LocationReference::heap_reference(reference)));
                        t.live();
                    }
                    let sync: FieldSynchronization = LocationReference::heap_reference_synchronization(reference);
                    rt::ok!(CfgAssembler::emit(
                        Self::assembler(this),
                        &mut rt::scoped(Instruction::new::<LoadReferenceInstruction>(
                            &mut rt::scoped(LoadReferenceInstruction::new(referenced_type, sync)).0
                        ))
                        .0
                    ));
                    VisitResult::construct_with_stack_range(
                        ret,
                        referenced_type,
                        CfgAssembler::top_range(Self::assembler(this), 1),
                    );
                    return;
                }
            }
        } else if LocationReference::is_bit_field_access(reference) {
            // First fetch the bitfield struct, then get the bits out of it.
            rt::local!(bit_field_struct, VisitResult);
            rt::ok!(Self::generate_fetch_from_location(
                bit_field_struct,
                this,
                LocationReference::bit_field_struct_location(reference)
            ));
            let _bit_field_struct = rt::guard(bit_field_struct);
            {
                rt::temp!(t, BitField);
                rt::temp!(t_2, LoadBitFieldInstruction);
                rt::temp!(t_3, Instruction);
                rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                    *t_3.p() = Instruction::new_2::<LoadBitFieldInstruction>({
                        LoadBitFieldInstruction::construct(t_2.p(), VisitResult::type_(bit_field_struct), {
                            BitField::construct_copy(t.p(), LocationReference::bit_field(reference));
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                }));
            }
            VisitResult::construct_with_stack_range(
                ret,
                *optional::<*const Type>::deref_mut_3(&mut rt::ok!(LocationReference::referenced_type(reference))),
                CfgAssembler::top_range(Self::assembler(this), 1),
            );
            return;
        } else {
            if LocationReference::is_heap_slice(reference) {
                {
                    report_error::<*const [i8; 62], *const [i8; 62]>(rt::literal(
                        b"fetching a value directly from an indexed field isn't allowed\0",
                    ));
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, Arguments);
                rt::temp!(t_3, VectorTypePtrAllocator);
                rt::ok!(Self::generate_call(
                    ret,
                    this,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), LocationReference::eval_function(reference));
                        t.live()
                    },
                    {
                        {
                            let v = t_2.p();
                            VisitResultVector::construct_copy(
                                &raw mut (*v).parameters,
                                LocationReference::call_arguments(reference),
                            );

                            (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                        }
                        t_2.live()
                    },
                    {
                        *t_3.p() = VectorTypePtrAllocator::new();
                        t_3.live()
                    },
                    false
                ));
            }
            return;
        }
    }

    pub unsafe fn generate_assign_to_location(
        this: *mut Self,
        reference: *const LocationReference,
        assignment_value: *const VisitResult,
    ) {
        if LocationReference::is_call_access(reference) {
            let mut arguments = rt::room!(Arguments);
            {
                VisitResultVector::construct_copy(
                    &raw mut arguments.parameters,
                    LocationReference::call_arguments(reference),
                );

                arguments.labels = VectorLocalLabelBindingPtrAllocator::new();
            }
            let _arguments = rt::guard(&raw mut arguments);
            VectorVisitResult::push_back_9(&raw mut arguments.parameters.base, assignment_value);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, Arguments);
                rt::temp!(t_3, VectorTypePtrAllocator);
                rt::temp!(t_4, VisitResult);
                rt::ok!(Self::generate_call(
                    t_4.p(),
                    this,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), LocationReference::assign_function(reference));
                        t.live()
                    },
                    {
                        Arguments::construct_copy(t_2.p(), &raw const arguments);
                        t_2.live()
                    },
                    {
                        *t_3.p() = VectorTypePtrAllocator::new();
                        t_3.live()
                    },
                    false
                ));
                t_4.live();
            }
        } else if LocationReference::is_variable_access(reference) {
            rt::local!(variable, VisitResult);
            VisitResult::construct_copy(variable, LocationReference::variable(reference));
            let _variable = rt::guard(variable);
            rt::local!(converted_value, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(Self::generate_implicit_convert(converted_value, this, VisitResult::type_(variable), {
                    VisitResult::construct_copy(t.p(), assignment_value);
                    t.live()
                }));
            }
            let _converted_value = rt::guard(converted_value);
            rt::ok!(CfgAssembler::poke(
                Self::assembler(this),
                *VisitResult::stack_range(variable),
                *VisitResult::stack_range(converted_value),
                optional::<*const Type>::from_v(VisitResult::type_(variable))
            ));
            // Local variables are detected by the existence of a binding. Assignment
            // to local variables is recorded to support lint errors.
            if LocationReference::binding(reference).to_bool() {
                Binding::<LocalValue>::set_written(*optional::<*mut Binding<LocalValue>>::deref_mut_3(
                    &mut LocationReference::binding(reference),
                ));
            }
        } else if LocationReference::is_heap_slice(reference) {
            {
                report_error::<*const [i8; 61], *const [i8; 61]>(rt::literal(
                    b"assigning a value directly to an indexed field isn't allowed\0",
                ));
                return rt::nothing();
            };
        } else if LocationReference::is_heap_reference(reference) {
            let referenced_type =
                *optional::<*const Type>::deref_mut_3(&mut rt::ok!(LocationReference::referenced_type(reference)));
            if rt::ok!(LocationReference::is_const(reference)) {
                {
                    rt::temp!(t, MessageBuilder);
                    {
                        MessageBuilder::throw({
                            rt::ok!(error_5::<[i8; 38], Type>(
                                t.p(),
                                rt::literal(b"cannot assign to const value of type \0"),
                                referenced_type
                            ));
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            if referenced_type == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
                // V8_ENABLE_UNDEFINED_DOUBLE
                {
                    rt::temp!(t, [basic_string<i8>; 1]);
                    rt::temp!(t_2, VectorStringAllocator);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_5, [VisitResult; 2]);
                    rt::temp!(t_6, Arguments);
                    rt::temp!(t_8, VectorTypePtrAllocator);
                    rt::temp!(t_7, VisitResult);
                    rt::ok!(Self::generate_call_qualified_name(
                        t_7.p(),
                        this,
                        {
                            QualifiedName::construct_with_namespace_qualification(
                                t_4.p(),
                                {
                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                        t_2.p(),
                                        initializer_list::<basic_string<i8>> {
                                            __begin: {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            }
                                                as *const basic_string<i8>,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"StoreFloat64OrUndefinedOrHole".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            {
                                let v = t_6.p();
                                VisitResultVector::construct(
                                    &raw mut (*v).parameters,
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            {
                                                let a = t_5.p() as *mut VisitResult;
                                                VisitResult::construct_copy(
                                                    a,
                                                    LocationReference::heap_reference(reference),
                                                );

                                                VisitResult::construct_copy(a.add(1), assignment_value);
                                            }
                                            t_5.live()
                                        } as *const VisitResult,
                                        __size: 2,
                                    },
                                );

                                (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                            }
                            t_6.live()
                        },
                        {
                            *t_8.p() = VectorTypePtrAllocator::new();
                            t_8.live()
                        },
                        false
                    ));
                    t_7.live();
                }
            } else {
                let mut struct_type: optional<*const StructType> = Type::struct_supertype(referenced_type);
                if struct_type.to_bool() {
                    let object = VisitResult::type_(assignment_value);
                    if !((**(object as *const *const TypeVtable)).is_subtype_of)(object, referenced_type) {
                        {
                            report_error_type::<18, *const Type, 21>(
                                rt::literal(b"Cannot assign to \0"),
                                referenced_type,
                                rt::literal(b" with value of type \0"),
                                VisitResult::type_(assignment_value),
                            );
                            return rt::nothing();
                        };
                    }
                    let range: *const VectorField = rt::ok!(AggregateType::fields(
                        *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                    ));
                    for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
                        let fieldname = &raw const (*field).name_and_type.name;
                        // Allow assignment of structs even if they contain const fields.
                        // Const on struct fields just disallows direct writes to them.
                        let ignore_stuct_field_constness = true;
                        {
                            rt::temp!(t, LocationReference);
                            rt::temp!(t_2, LocationReference);
                            rt::temp!(t_3, VisitResult);
                            rt::temp!(t_4, VisitResult);
                            rt::ok!(Self::generate_assign_to_location(
                                this,
                                {
                                    rt::ok!(Self::generate_field_access(
                                        t_2.p(),
                                        this,
                                        {
                                            LocationReference::construct_copy(t.p(), reference);
                                            t.live()
                                        },
                                        fieldname,
                                        ignore_stuct_field_constness,
                                        optional::<SourcePosition>::new()
                                    ));
                                    t_2.live()
                                },
                                {
                                    rt::ok!(project_struct_field(
                                        t_4.p(),
                                        {
                                            VisitResult::construct_copy(t_3.p(), assignment_value);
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
                        rt::ok!(Self::generate_copy(t.p(), this, LocationReference::heap_reference(reference)));
                        t.live();
                    }
                    rt::local!(converted_assignment_value, VisitResult);
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(Self::generate_implicit_convert(converted_assignment_value, this, referenced_type, {
                            VisitResult::construct_copy(t.p(), assignment_value);
                            t.live()
                        }));
                    }
                    let _converted_assignment_value = rt::guard(converted_assignment_value);
                    if referenced_type == rt::ok!(TypeOracle::get_float64_type()) {
                        let mut silenced_float_value = rt::room!(VisitResult);
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, [VisitResult; 1]);
                            rt::temp!(t_3, Arguments);
                            rt::temp!(t_4, VectorTypePtrAllocator);
                            rt::ok!(Self::generate_call(
                                &raw mut silenced_float_value,
                                this,
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Float64SilenceNaN".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                {
                                    {
                                        let v = t_3.p();
                                        VisitResultVector::construct(
                                            &raw mut (*v).parameters,
                                            initializer_list::<VisitResult> {
                                                __begin: {
                                                    let a = t_2.p() as *mut VisitResult;
                                                    VisitResult::construct_copy(a, assignment_value);
                                                    t_2.live()
                                                }
                                                    as *const VisitResult,
                                                __size: 1,
                                            },
                                        );

                                        (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                                    }
                                    t_3.live()
                                },
                                {
                                    *t_4.p() = VectorTypePtrAllocator::new();
                                    t_4.live()
                                },
                                false
                            ));
                        }
                        let _silenced_float_value = rt::guard(&raw mut silenced_float_value);
                        rt::ok!(CfgAssembler::poke(
                            Self::assembler(this),
                            *VisitResult::stack_range(converted_assignment_value),
                            *VisitResult::stack_range(&raw const silenced_float_value),
                            optional::<*const Type>::from_v_ref(referenced_type)
                        ));
                    }
                    rt::ok!(CfgAssembler::emit(
                        Self::assembler(this),
                        &mut rt::scoped(Instruction::new::<StoreReferenceInstruction>(
                            &mut rt::scoped(StoreReferenceInstruction::new(referenced_type)).0
                        ))
                        .0
                    ));
                }
            }
        } else if LocationReference::is_bit_field_access(reference) {
            // First fetch the bitfield struct, then set the updated bits, then store
            // it back to where we found it.
            rt::local!(bit_field_struct, VisitResult);
            rt::ok!(Self::generate_fetch_from_location(
                bit_field_struct,
                this,
                LocationReference::bit_field_struct_location(reference)
            ));
            let _bit_field_struct = rt::guard(bit_field_struct);
            rt::local!(converted_value, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::ok!(Self::generate_implicit_convert(
                    converted_value,
                    this,
                    *optional::<*const Type>::deref_mut_3(&mut rt::ok!(LocationReference::referenced_type(reference))),
                    {
                        VisitResult::construct_copy(t.p(), assignment_value);
                        t.live()
                    }
                ));
            }
            let _converted_value = rt::guard(converted_value);
            rt::local!(updated_bit_field_struct, VisitResult);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                rt::ok!(Self::generate_set_bit_field(
                    updated_bit_field_struct,
                    this,
                    VisitResult::type_(bit_field_struct),
                    LocationReference::bit_field(reference),
                    {
                        VisitResult::construct_copy(t.p(), bit_field_struct);
                        t.live()
                    },
                    {
                        VisitResult::construct_copy(t_2.p(), converted_value);
                        t_2.live()
                    },
                    false
                ));
            }
            let _updated_bit_field_struct = rt::guard(updated_bit_field_struct);
            rt::ok!(Self::generate_assign_to_location(
                this,
                LocationReference::bit_field_struct_location(reference),
                updated_bit_field_struct
            ));
        } else {
            {
                report_error_i8_4::<43, *const basic_string<i8>, *const basic_string<i8>>(
                    rt::literal(b"cannot assign to const-bound or temporary \0"),
                    LocationReference::temporary_description(reference),
                );
                return rt::nothing();
            };
        }
    }

    pub unsafe fn generate_pointer_call(
        ret: *mut VisitResult,
        this: *mut Self,
        callee: *mut Expression,
        arguments: *const Arguments,
        is_tailcall: bool,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        let mut parameter_types = rt::room!(VectorTypePtrAllocator);
        VisitResultVector::compute_type_vector(&raw mut parameter_types, &raw const (*arguments).parameters);
        let _parameter_types = rt::guard(&raw mut parameter_types);
        rt::local!(callee_result, VisitResult);
        rt::ok!(Self::visit_expression(callee_result, this, callee));
        let _callee_result = rt::guard(callee_result);
        if !TypeBase::is_builtin_pointer_type(VisitResult::type_(callee_result) as *const TypeBase) {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            rt::ok!(print_type(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"Expected a function pointer type but found ".as_ptr()
                ),
                VisitResult::type_(callee_result)
            ));
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let type_: *const BuiltinPointerType =
            BuiltinPointerType::cast(VisitResult::type_(callee_result) as *const TypeBase);
        if VectorTypePtrAllocator::size(BuiltinPointerType::parameter_types(type_))
            != VectorTypePtrAllocator::size(&raw const parameter_types)
        {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                rt::ok!(print_type(
                                    print_str(
                                        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"parameter count mismatch calling function pointer with Type: ".as_ptr()
                                    ),
                                    type_ as *const Type
                                )),
                                c" - expected ".as_ptr(),
                            ),
                            {
                                to_string_usize(
                                    t.p(),
                                    VectorTypePtrAllocator::size(BuiltinPointerType::parameter_types(type_)),
                                );
                                t.live()
                            },
                        ),
                        c", found ".as_ptr(),
                    ),
                    {
                        to_string_usize(t_2.p(), VectorTypePtrAllocator::size(&raw const parameter_types));
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        let mut types = rt::room!(ParameterTypes);
        VectorTypePtrAllocator::construct_copy_2(&raw mut types.types, BuiltinPointerType::parameter_types(type_));
        types.var_args = false;
        let _types = rt::guard(&raw mut types);
        rt::local!(sig, Signature);
        Signature::construct(sig);
        let _sig = rt::guard(sig);
        ParameterTypes::assign(&raw mut (*sig).parameter_types, &raw const types);
        if !rt::ok!(is_compatible_signature(sig, &raw const parameter_types, 0)) {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            print_str(
                rt::ok!(print_type_ptr(
                    print_str(
                        rt::ok!(print_type_ptr(
                            print_str(
                                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"parameters do not match function pointer signature. Expected: (".as_ptr()
                            ),
                            BuiltinPointerType::parameter_types(type_)
                        )),
                        c") but got: (".as_ptr()
                    ),
                    &raw const parameter_types
                )),
                c")".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), stream);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        {
            rt::temp!(t, VisitResult);
            VisitResult::assign_move(callee_result, {
                rt::ok!(Self::generate_copy(t.p(), this, callee_result));
                t.live()
            });
        }
        let mut arg_range: StackRange = CfgAssembler::top_range(Self::assembler(this), 0);
        let mut current: usize = 0;
        while current < VectorVisitResult::size(&raw const (*arguments).parameters.base) {
            let to_type = *VectorTypePtrAllocator::index_const(BuiltinPointerType::parameter_types(type_), current);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                StackRange::extend(
                    &raw mut arg_range,
                    *VisitResult::stack_range({
                        rt::ok!(Self::generate_implicit_convert(t_2.p(), this, to_type, {
                            VisitResult::construct_copy(
                                t.p(),
                                VectorVisitResult::index_const(&raw const (*arguments).parameters.base, current),
                            );
                            t.live()
                        }));
                        t_2.live()
                    }),
                );
            }
            current += 1;
        }
        rt::ok!(CfgAssembler::emit(
            Self::assembler(this),
            &mut rt::scoped(Instruction::new::<CallBuiltinPointerInstruction>(
                &mut rt::scoped(CallBuiltinPointerInstruction::new(is_tailcall, type_, arg_range.size())).0
            ))
            .0
        ));
        if is_tailcall {
            rt::ok!(VisitResult::never_result(ret));
            return;
        }
        {
            rt::temp!(t, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                VisitResult::construct_with_stack_range(
                    t.p(),
                    BuiltinPointerType::return_type(type_),
                    CfgAssembler::top_range(Self::assembler(this), 1),
                );
                t.live()
            }));
        }
    }

    pub unsafe fn add_call_parameter(
        this: *mut Self,
        callable: *mut Callable,
        parameter: *mut VisitResult,
        parameter_type: *const Type,
        converted_arguments: *mut VectorVisitResult,
        argument_range: *mut StackRange,
        constexpr_arguments: *mut VectorStringAllocator,
        inline_macro: bool,
    ) {
        rt::scoped!(VisitResult, converted = VisitResult::new());
        if VectorVisitResult::size(converted_arguments) < (*Callable::signature(callable)).implicit_count
            && TypeBase::is_top_type(VisitResult::type_(parameter) as *const TypeBase)
        {
            {
                rt::temp!(t, VisitResult);
                VisitResult::assign_move(&raw mut converted, {
                    rt::ok!(Self::generate_copy(t.p(), this, parameter));
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, VisitResult);
                VisitResult::assign_move(&raw mut converted, {
                    rt::ok!(Self::generate_implicit_convert(t_2.p(), this, parameter_type, {
                        VisitResult::construct_copy(t.p(), parameter);
                        t.live()
                    }));
                    t_2.live()
                });
            }
        }
        VectorVisitResult::push_back_9(converted_arguments, &raw const converted);
        if !inline_macro {
            if VisitResult::is_on_stack(&raw const converted) {
                StackRange::extend(argument_range, *VisitResult::stack_range(&raw const converted));
            } else {
                VectorStringAllocator::push_back_string_basic_string(
                    constexpr_arguments,
                    VisitResult::constexpr_value(&raw const converted),
                );
            }
        }
    }
}

pub unsafe fn get_class_instance_type_range(
    ret: *mut PairStringBasicStringConstStringBasicStringConst,
    class_type: *const ClassType,
) {
    PairStringBasicStringConstStringBasicStringConst::construct(ret);
    let _result = rt::guard(ret);
    if ClassType::instance_type_range(class_type).to_bool_3() {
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
        let mut type_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                &raw mut type_name,
                {
                    capify_string_with_underscores(t.p(), AggregateType::name(class_type as *const AggregateType));
                    t.live()
                },
                c"_TYPE".as_ptr(),
            );
        }
        let _type_name = rt::guard(&raw mut type_name);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_2, PairStringBasicStringConstStringBasicStringConst);
            PairStringBasicStringConstStringBasicStringConst::assign_move_string(ret, {
                make_pair_move_2::<basic_string<i8>, basic_string<i8>, *mut basic_string<i8>>(
                    t_2.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_str(t.p(), c"static_cast<InstanceType>(FIRST_".as_ptr(), &raw const type_name);
                                t.live()
                            },
                            c")".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        add_move_str(
                            t_5.p(),
                            {
                                add_str(t_4.p(), c"static_cast<InstanceType>(LAST_".as_ptr(), &raw const type_name);
                                t_4.live()
                            },
                            c")".as_ptr(),
                        );
                        t_5.live()
                    },
                );
                t_2.live()
            });
        }
    } else {
        {
            report_error::<*const [i8; 107], *const [i8; 107]>(rt::literal(b"%Min/MaxInstanceType must take a class type that is either a string or has a generated instance type range\0"));
            return rt::nothing();
        };
    }
    core::mem::forget(_result);
}

impl ImplementationVisitor {
    pub unsafe fn generate_call_callable(
        ret: *mut VisitResult,
        this: *mut Self,
        callable: *mut Callable,
        this_reference: *mut optional_2<LocationReference, OptionalMoveBaseLocationReference>,
        arguments: *mut Arguments,
        specialization_types: *const VectorTypePtrAllocator,
        is_tailcall: bool,
    ) {
        check!(
            Declarable::position(callable as *const Declarable).source.is_valid(),
            c"callable->Position().source.IsValid()"
        );
        let stream = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
        if !stream.is_null() {
            SetSourceId::insert_move_source_id(
                &raw mut (*stream).required_builtin_includes,
                &mut Declarable::position(callable as *const Declarable).source,
            );
        }
        let return_type = (*Callable::signature(callable)).return_type;
        if is_tailcall {
            let builtin: *mut Builtin =
                Builtin::dynamic_cast(*ContextualVariable::<CurrentCallable, *mut Callable>::get() as *mut Declarable);
            if !builtin.is_null() {
                let outer_return_type = (*Callable::signature(builtin as *const Callable)).return_type;
                if !((**(return_type as *const *const TypeVtable)).is_subtype_of)(return_type, outer_return_type) {
                    {
                        rt::temp!(t, MessageBuilder);
                        rt::ok!(error_i8_4::<36, *const Type, 29, Type>(
                            t.p(),
                            rt::literal(b"Cannot tailcall, type of result is \0"),
                            return_type,
                            rt::literal(b" but should be a subtype of \0"),
                            outer_return_type,
                            rt::literal(b".\0")
                        ));
                        t.live();
                    }
                }
            } else {
                {
                    rt::temp!(t, MessageBuilder);
                    error::<*const [i8; 42], *const [i8; 42]>(
                        t.p(),
                        rt::literal(b"Tail calls are only allowed from builtins\0"),
                    );
                    t.live();
                }
            }
        }
        let mut inline_macro: bool =
            ((**(callable as *const *const CallableVtable)).should_be_inlined)(callable, (*this).output_type as i32);
        rt::scoped!(VectorVisitResult, implicit_arguments = VectorVisitResult::new());
        let mut i: usize = 0;
        while i < (*Callable::signature(callable)).implicit_count {
            {
                rt::local!(implicit_name, basic_string<i8>);
                <basic_string<i8>>::construct_copy(
                    implicit_name,
                    &raw const (**VectorIdentifier_2::index_const(
                        &raw const (*Callable::signature(callable)).parameter_names,
                        i,
                    ))
                    .value,
                );
                let _implicit_name = rt::guard(implicit_name);
                let mut val: optional<*mut Binding<LocalValue>> =
                    rt::ok!(Self::try_lookup_local_value(this, implicit_name));
                if val.to_bool() {
                    {
                        rt::temp!(t, LocationReference);
                        rt::temp!(t_2, VisitResult);
                        VectorVisitResult::push_back_move_move_10(&raw mut implicit_arguments, {
                            rt::ok!(Self::generate_fetch_from_location(t_2.p(), this, {
                                rt::ok!(LocalValue::get_location_reference(
                                    t.p(),
                                    *optional::<*mut Binding<LocalValue>>::deref_mut(&raw mut val) as *mut LocalValue,
                                    *optional::<*mut Binding<LocalValue>>::deref_mut(&raw mut val)
                                ));
                                t.live()
                            }));
                            t_2.live()
                        });
                    }
                } else {
                    rt::local!(unititialized, VisitResult);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        rt::temp!(t_5, basic_string<i8>);
                        VisitResult::top_type_result(
                            unititialized,
                            {
                                add_move_move(
                                    t_5.p(),
                                    {
                                        add_move_str(
                                            t_4.p(),
                                            {
                                                add_move(
                                                    t_3.p(),
                                                    {
                                                        add_move_str(
                                                            t_2.p(),
                                                            {
                                                                add_str(
                                                                    t.p(),
                                                                    c"implicit parameter '".as_ptr(),
                                                                    implicit_name,
                                                                );
                                                                t.live()
                                                            },
                                                            c"' is not defined when invoking ".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    },
                                                    Callable::readable_name(callable),
                                                );
                                                t_3.live()
                                            },
                                            c" at ".as_ptr(),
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
                            *VectorTypePtrAllocator::index_const(
                                &raw const (*Callable::signature(callable)).parameter_types.types,
                                i,
                            ),
                        );
                    }
                    let _unititialized = rt::guard(unititialized);
                    VectorVisitResult::push_back_9(&raw mut implicit_arguments, unititialized);
                }
                let type_: *const Type = VisitResult::type_(VectorVisitResult::back(&raw mut implicit_arguments));
                let top_type: *const TopType = TopType::dynamic_cast(type_ as *const TypeBase);
                if !top_type.is_null() {
                    if !Declarable::is_macro(callable as *const Declarable) || Callable::is_external(callable) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            {
                                report_error_i8_4::<84, *const basic_string<i8>, basic_string<i8>>(rt::literal(b"unititialized implicit parameters can only be passed to Torque-defined macros: the \0"), {
                                TopType::reason(t.p(), top_type);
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
        rt::scoped!(VectorVisitResult, converted_arguments = VectorVisitResult::new());
        let mut argument_range: StackRange = CfgAssembler::top_range(Self::assembler(this), 0);
        rt::scoped!(VectorStringAllocator, constexpr_arguments = VectorStringAllocator::new());
        let mut current: usize = 0;
        while current < (*Callable::signature(callable)).implicit_count {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(Self::add_call_parameter(
                    this,
                    callable,
                    {
                        VisitResult::construct_copy(
                            t.p(),
                            VectorVisitResult::index(&raw mut implicit_arguments, current),
                        );
                        t.live()
                    },
                    *VectorTypePtrAllocator::index_const(
                        &raw const (*Callable::signature(callable)).parameter_types.types,
                        current
                    ),
                    &raw mut converted_arguments,
                    &raw mut argument_range,
                    &raw mut constexpr_arguments,
                    inline_macro
                ));
            }
            current += 1;
        }
        if optional_2::<LocationReference, OptionalMoveBaseLocationReference>::to_bool_2(this_reference) {
            let method: *mut Method = Method::cast(callable as *mut Declarable);
            // By now, the this reference should either be a variable, a temporary or
            // a Slice. In either case the fetch of the VisitResult should succeed.
            rt::local!(this_value, VisitResult);
            VisitResult::construct_copy(
                this_value,
                LocationReference::get_visit_result(
                    optional_2::<LocationReference, OptionalMoveBaseLocationReference>::arrow_mut(this_reference),
                ),
            );
            let _this_value = rt::guard(this_value);
            if inline_macro {
                let object = VisitResult::type_(this_value);
                if !((**(object as *const *const TypeVtable)).is_subtype_of)(
                    object,
                    Method::aggregate_type(method) as *const Type,
                ) {
                    {
                        report_error_type::<37, *mut AggregateType, 20>(
                            rt::literal(b"this parameter must be a subtype of \0"),
                            Method::aggregate_type(method),
                            rt::literal(b" but it is of type \0"),
                            VisitResult::type_(this_value),
                        );
                        return rt::nothing();
                    };
                }
            } else {
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(Self::add_call_parameter(
                        this,
                        callable,
                        {
                            VisitResult::construct_copy(t.p(), this_value);
                            t.live()
                        },
                        Method::aggregate_type(method) as *const Type,
                        &raw mut converted_arguments,
                        &raw mut argument_range,
                        &raw mut constexpr_arguments,
                        inline_macro
                    ));
                }
            }
            current = current.wrapping_add(1);
        }
        {
            for arg in rt::each(
                VectorVisitResult::begin(&raw mut (*arguments).parameters.base).__i,
                VectorVisitResult::end(&raw mut (*arguments).parameters.base).__i,
            ) {
                let to_type: *const Type =
                    if current >= VectorTypePtrAllocator::size(Signature::types(Callable::signature(callable))) {
                        rt::ok!(TypeOracle::get_object_type())
                    } else {
                        *VectorTypePtrAllocator::index_const(Signature::types(Callable::signature(callable)), {
                            let v = current;
                            current += 1;
                            v
                        })
                    };
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(Self::add_call_parameter(
                        this,
                        callable,
                        {
                            VisitResult::construct_copy(t.p(), arg);
                            t.live()
                        },
                        to_type,
                        &raw mut converted_arguments,
                        &raw mut argument_range,
                        &raw mut constexpr_arguments,
                        inline_macro
                    ));
                }
            }
        }
        let label_count: usize = VectorLabelDeclaration::size(&raw const (*Callable::signature(callable)).labels);
        if label_count != VectorLocalLabelBindingPtrAllocator::size(&raw const (*arguments).labels) {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"unexpected number of otherwise labels for ".as_ptr(),
                                        ),
                                        Callable::readable_name(callable),
                                    ),
                                    c" (expected ".as_ptr(),
                                ),
                                {
                                    to_string_usize(t.p(), label_count);
                                    t.live()
                                },
                            ),
                            c" found ".as_ptr(),
                        ),
                        {
                            to_string_usize(
                                t_2.p(),
                                VectorLocalLabelBindingPtrAllocator::size(&raw const (*arguments).labels),
                            );
                            t_2.live()
                        },
                    ),
                    c")".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if Callable::is_transitioning(callable) {
            if !Callable::is_transitioning(*ContextualVariable::<CurrentCallable, *mut Callable>::get()) {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                rt::ok!(print_callable(
                    print_str(
                        rt::ok!(print_callable(
                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            *ContextualVariable::<CurrentCallable, *mut Callable>::get()
                        )),
                        c" isn't marked transitioning but calls the transitioning ".as_ptr()
                    ),
                    callable
                ));
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), s);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
        }
        let builtin: *mut Builtin = Builtin::dynamic_cast(callable as *mut Declarable);
        if !builtin.is_null() {
            let catch_block: optional<*mut Block> = rt::ok!(Self::get_catch_block(this));
            rt::ok!(CfgAssembler::emit(
                Self::assembler(this),
                &mut rt::scoped(Instruction::new::<CallBuiltinInstruction>(
                    &mut rt::scoped(CallBuiltinInstruction::new(
                        is_tailcall,
                        builtin,
                        argument_range.size(),
                        catch_block
                    ))
                    .0
                ))
                .0
            ));
            rt::ok!(Self::generate_catch_block(this, catch_block));
            if is_tailcall {
                rt::ok!(VisitResult::never_result(ret));
            } else if Type::is_never(return_type) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, AbortInstruction);
                    rt::temp!(t_3, Instruction);
                    rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                        *t_3.p() = Instruction::new_2::<AbortInstruction>({
                            AbortInstruction::construct(t_2.p(), AbortInstructionKind::Unreachable, {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    rt::EMPTY.as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    }));
                }
                rt::ok!(VisitResult::never_result(ret));
                return;
            } else {
                let mut slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                if Builtin::is_stub(builtin) {
                    if slot_count < 1 || slot_count > 2 {
                        {
                            report_error_i8_4::<79, *mut usize, *mut usize>(
                                rt::literal(
                                    b"Builtin with stub linkage is expected to return one or two values but returns \0",
                                ),
                                &raw mut slot_count,
                            );
                            return rt::nothing();
                        };
                    }
                } else if slot_count != 1 {
                    {
                        report_error_i8_4::<69, *mut usize, *mut usize>(
                            rt::literal(b"Builtin with JS linkage is expected to return one value but returns \0"),
                            &raw mut slot_count,
                        );
                        return rt::nothing();
                    };
                }
                VisitResult::construct_with_stack_range(
                    ret,
                    return_type,
                    CfgAssembler::top_range(Self::assembler(this), slot_count),
                );
                return;
            }
        } else {
            let macro_: *mut Macro = Macro::dynamic_cast(callable as *mut Declarable);
            if !macro_.is_null() {
                if is_tailcall {
                    {
                        report_error::<*const [i8; 24], *const [i8; 24]>(rt::literal(b"can't tail call a macro\0"));
                        return rt::nothing();
                    };
                }
                Macro::set_used(macro_);
                // If we're currently generating a C++ macro and it's calling another macro,
                // then we need to make sure that we also generate C++ code for the called
                // macro within the same -inl.inc file.
                if matches!((*this).output_type, OutputType::CCDebug) && !inline_macro {
                    let torque_macro: *mut TorqueMacro = TorqueMacro::dynamic_cast(macro_ as *mut Declarable);
                    if !torque_macro.is_null() {
                        let streams = *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get();
                        let file: SourceId = if !streams.is_null() { (*streams).file } else { SourceId::invalid() };
                        GlobalContext::ensure_in_cc_debug_output_list(torque_macro, file);
                    }
                }
                // TODO(torque-builder): Consider a function builder here.
                if ((**(return_type as *const *const TypeVtable)).is_constexpr)(return_type) {
                    rt::local!(result, basic_stringstream);
                    basic_stringstream::construct(result);
                    let _result = rt::guard(result);
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"(".as_ptr(),
                    );
                    let mut first = true;
                    {
                        match (*this).output_type {
                            OutputType::CSA => {
                                if GlobalContext::output_rust() {
                                    {
                                        rt::temp!(t, basic_string<i8>);
                                        print_str(
                                            print_string(
                                                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
                                                {
                                                    rt::ok!(RustGenerator::macro_name(t.p(), macro_));
                                                    t.live()
                                                },
                                            ),
                                            c"(state_".as_ptr(),
                                        );
                                    }
                                    first = false;
                                } else {
                                    let extern_macro: *mut ExternMacro =
                                        ExternMacro::dynamic_cast(macro_ as *mut Declarable);
                                    if !extern_macro.is_null() {
                                        print_str(
                                            print_string(
                                                print_str(
                                                    print_string(
                                                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                            as *mut basic_ostream,
                                                        ExternMacro::external_assembler_name(extern_macro),
                                                    ),
                                                    c"(state_).".as_ptr(),
                                                ),
                                                Callable::external_name(extern_macro as *const Callable),
                                            ),
                                            c"(".as_ptr(),
                                        );
                                    } else {
                                        print_str(
                                            print_string(
                                                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
                                                Callable::external_name(macro_ as *const Callable),
                                            ),
                                            c"(state_".as_ptr(),
                                        );
                                        first = false;
                                    }
                                }
                            }
                            OutputType::CCDebug => {
                                let extern_macro: *mut ExternMacro =
                                    ExternMacro::dynamic_cast(macro_ as *mut Declarable);
                                {
                                    rt::check!(!extern_macro.is_null(), v8_fatal, c"(extern_macro) != nullptr");
                                }
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    print_str(
                                        print_string(
                                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            {
                                                ExternMacro::cc_debug_name(t.p(), extern_macro);
                                                t.live()
                                            },
                                        ),
                                        c"(accessor".as_ptr(),
                                    );
                                }
                                first = false;
                            }
                        }
                    }
                    {
                        for arg in rt::each(
                            VectorVisitResult::begin(&raw mut converted_arguments).__i,
                            VectorVisitResult::end(&raw mut converted_arguments).__i,
                        ) {
                            if !first {
                                print_str(
                                    (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c", ".as_ptr(),
                                );
                            }
                            first = false;
                            print_string(
                                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                VisitResult::constexpr_value(arg),
                            );
                        }
                    }
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"))".as_ptr(),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        VisitResult::construct(ret, return_type, {
                            basic_stringstream::str(t.p(), result);
                            t.live()
                        });
                    }
                } else if inline_macro {
                    rt::scoped!(VectorBlockPtrAllocator_2, label_blocks = VectorBlockPtrAllocator_2::new());
                    VectorBlockPtrAllocator_2::reserve_4(
                        &raw mut label_blocks,
                        VectorLocalLabelBindingPtrAllocator::size(&raw const (*arguments).labels),
                    );
                    for label in rt::values(
                        VectorLocalLabelBindingPtrAllocator::begin(&raw mut (*arguments).labels).__i,
                        VectorLocalLabelBindingPtrAllocator::end(&raw mut (*arguments).labels).__i,
                    ) {
                        VectorBlockPtrAllocator_2::push_back_4(&raw mut label_blocks, (*label).base.block);
                    }
                    {
                        rt::temp!(t, optional_2<LocationReference, OptionalMoveBaseLocationReference>);
                        rt::ok!(Self::inline_macro(
                            ret,
                            this,
                            macro_,
                            {
                                optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_copy_location_reference(t.p(), this_reference);
                                t.live()
                            },
                            &raw const converted_arguments,
                            &raw const label_blocks
                        ));
                    }
                    return;
                } else if VectorLocalLabelBindingPtrAllocator::empty(&raw const (*arguments).labels)
                    && return_type != rt::ok!(TypeOracle::get_never_type())
                {
                    let catch_block: optional<*mut Block> = rt::ok!(Self::get_catch_block(this));
                    {
                        rt::temp!(t, VectorStringAllocator);
                        rt::temp!(t_2, CallCsaMacroInstruction);
                        rt::temp!(t_3, Instruction);
                        rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                            *t_3.p() = Instruction::new::<CallCsaMacroInstruction>({
                                CallCsaMacroInstruction::construct(
                                    t_2.p(),
                                    macro_,
                                    {
                                        *t.p() = VectorStringAllocator::new_move(&raw mut constexpr_arguments);
                                        t.live()
                                    },
                                    catch_block,
                                );
                                t_2.live()
                            });
                            t_3.live()
                        }));
                    }
                    rt::ok!(Self::generate_catch_block(this, catch_block));
                    let return_slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                    VisitResult::construct_with_stack_range(
                        ret,
                        return_type,
                        CfgAssembler::top_range(Self::assembler(this), return_slot_count),
                    );
                    return;
                } else {
                    let mut return_continuation: optional<*mut Block> = optional::<*mut Block>::new_4();
                    if return_type != rt::ok!(TypeOracle::get_never_type()) {
                        return_continuation = optional::<*mut Block>::from_v(CfgAssembler::new_block(
                            Self::assembler(this),
                            &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                            false,
                        ));
                    }
                    rt::scoped!(VectorBlockPtrAllocator_2, label_blocks = VectorBlockPtrAllocator_2::new());
                    for _ in 0..label_count {
                        VectorBlockPtrAllocator_2::push_back_move_move_5(
                            &raw mut label_blocks,
                            CfgAssembler::new_block(
                                Self::assembler(this),
                                &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                                false,
                            ),
                        );
                    }
                    let catch_block: optional<*mut Block> = rt::ok!(Self::get_catch_block(this));
                    {
                        rt::temp!(t, VectorStringAllocator);
                        rt::temp!(t_2, VectorBlockPtrAllocator_2);
                        rt::temp!(t_3, CallCsaMacroAndBranchInstruction);
                        rt::temp!(t_4, Instruction);
                        rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                            *t_4.p() = Instruction::new::<CallCsaMacroAndBranchInstruction>({
                                CallCsaMacroAndBranchInstruction::construct(
                                    t_3.p(),
                                    macro_,
                                    {
                                        VectorStringAllocator::construct_copy_3(t.p(), &raw const constexpr_arguments);
                                        t.live()
                                    },
                                    return_continuation,
                                    {
                                        VectorBlockPtrAllocator_2::construct_copy_2(t_2.p(), &raw const label_blocks);
                                        t_2.live()
                                    },
                                    catch_block,
                                );
                                t_3.live()
                            });
                            t_4.live()
                        }));
                    }
                    rt::ok!(Self::generate_catch_block(this, catch_block));
                    for i in 0..label_count {
                        let label = *VectorLocalLabelBindingPtrAllocator::index(&raw mut (*arguments).labels, i);
                        let callee_label_parameters: usize = VectorTypePtrAllocator::size(
                            &raw const (*VectorLabelDeclaration::index_const(
                                &raw const (*Callable::signature(callable)).labels,
                                i,
                            ))
                            .types,
                        );
                        if VectorTypePtrAllocator::size(&raw const (*label).base.parameter_types)
                            != callee_label_parameters
                        {
                            rt::local!(s, basic_stringstream);
                            basic_stringstream::construct(s);
                            let _s = rt::guard(s);
                            {
                                rt::temp!(t, basic_string<i8>);
                                rt::temp!(t_2, basic_string<i8>);
                                print_str(
                                    print_string(
                                        print_str(
                                            print_string(
                                                print_str(
                                                    print_string(
                                                        print_str(
                                                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                                as *mut basic_ostream,
                                                            c"label ".as_ptr(),
                                                        ),
                                                        Binding::<LocalLabel>::name(label),
                                                    ),
                                                    c" doesn't have the right number of parameters (found ".as_ptr(),
                                                ),
                                                {
                                                    to_string_usize(
                                                        t.p(),
                                                        VectorTypePtrAllocator::size(
                                                            &raw const (*label).base.parameter_types,
                                                        ),
                                                    );
                                                    t.live()
                                                },
                                            ),
                                            c" expected ".as_ptr(),
                                        ),
                                        {
                                            to_string_usize(t_2.p(), callee_label_parameters);
                                            t_2.live()
                                        },
                                    ),
                                    c")".as_ptr(),
                                );
                            }
                            {
                                rt::temp!(t, basic_string<i8>);
                                {
                                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                                        basic_stringstream::str(t.p(), s);
                                        t.live()
                                    });
                                    return rt::nothing();
                                }
                            }
                        }
                        CfgAssembler::bind(
                            Self::assembler(this),
                            *VectorBlockPtrAllocator_2::index(&raw mut label_blocks, i),
                        );
                        {
                            rt::temp!(t, VectorTypePtrAllocator);
                            rt::ok!(CfgAssembler::goto_with_preserved_slots(
                                Self::assembler(this),
                                (*label).base.block,
                                VectorTypePtrAllocator::size({
                                    rt::ok!(lower_parameter_types(
                                        t.p(),
                                        &raw const (*VectorLabelDeclaration::index_const(
                                            &raw const (*Callable::signature(callable)).labels,
                                            i
                                        ))
                                        .types
                                    ));
                                    t.live()
                                })
                            ));
                        }
                        let mut j: usize = 0;
                        let range = &raw const (*VectorLabelDeclaration::index_const(
                            &raw const (*Callable::signature(callable)).labels,
                            i,
                        ))
                        .types;
                        for t in rt::values(
                            VectorTypePtrAllocator::begin_const(range).__i,
                            VectorTypePtrAllocator::end_const(range).__i,
                        ) {
                            let parameter_type =
                                *VectorTypePtrAllocator::index(&raw mut (*label).base.parameter_types, j);
                            if !((**(t as *const *const TypeVtable)).is_subtype_of)(t, parameter_type) {
                                {
                                    report_error_type_type(
                                        rt::literal(b"mismatch of label parameters (label expects \0"),
                                        parameter_type,
                                        rt::literal(b" but macro produces \0"),
                                        t,
                                        rt::literal(b" for parameter \0"),
                                        &mut (i + 1),
                                        rt::literal(b")\0"),
                                    );
                                    return rt::nothing();
                                };
                            }
                            j = j.wrapping_add(1);
                        }
                    }
                    if return_continuation.to_bool() {
                        CfgAssembler::bind(
                            Self::assembler(this),
                            *optional::<*mut Block>::deref_mut(&raw mut return_continuation),
                        );
                        let return_slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                        VisitResult::construct_with_stack_range(
                            ret,
                            return_type,
                            CfgAssembler::top_range(Self::assembler(this), return_slot_count),
                        );
                        return;
                    } else {
                        rt::ok!(VisitResult::never_result(ret));
                        return;
                    }
                }
            } else {
                let runtime_function: *mut RuntimeFunction = RuntimeFunction::dynamic_cast(callable as *mut Declarable);
                if !runtime_function.is_null() {
                    let catch_block: optional<*mut Block> = rt::ok!(Self::get_catch_block(this));
                    rt::ok!(CfgAssembler::emit(
                        Self::assembler(this),
                        &mut rt::scoped(Instruction::new::<CallRuntimeInstruction>(
                            &mut rt::scoped(CallRuntimeInstruction::new(
                                is_tailcall,
                                runtime_function,
                                argument_range.size(),
                                catch_block
                            ))
                            .0
                        ))
                        .0
                    ));
                    rt::ok!(Self::generate_catch_block(this, catch_block));
                    if is_tailcall || return_type == rt::ok!(TypeOracle::get_never_type()) {
                        rt::ok!(VisitResult::never_result(ret));
                    } else {
                        let mut slot_count: usize = rt::ok!(lowered_slot_count(return_type));
                        // TODO(turbofan): Actually, runtime functions have to return a value, so
                        // we should assert slot_count == 1 here.
                        VisitResult::construct_with_stack_range(
                            ret,
                            return_type,
                            CfgAssembler::top_range(Self::assembler(this), slot_count),
                        );
                    }
                } else {
                    let intrinsic: *mut Intrinsic = Intrinsic::dynamic_cast(callable as *mut Declarable);
                    if !intrinsic.is_null() {
                        if eq_str(Callable::external_name(intrinsic as *const Callable), c"%SizeOf".as_ptr()) {
                            if VectorTypePtrAllocator::size(specialization_types) != 1 {
                                {
                                    report_error::<*const [i8; 42], *const [i8; 42]>(rt::literal(
                                        b"%SizeOf must take a single type parameter\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            let type_ = *VectorTypePtrAllocator::index_const(specialization_types, 0);
                            rt::local!(size_string, basic_string<i8>);
                            <basic_string<i8>>::construct(size_string);
                            let _size_string = rt::guard(size_string);
                            {
                                rt::local!(size, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
                                rt::ok!(size_of_(size, type_));
                                let _size = rt::guard(size);
                                if optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::to_bool(size)
                                {
                                    <basic_string<i8>>::assign_str_str_2(
                                        size_string,
                                        get_1_tuple_ref::<usize, basic_string<i8>>(optional_2::<
                                            TupleStringBasicStringUsize,
                                            OptionalMoveBaseUsizeTuple,
                                        >::deref_mut(
                                            size
                                        )),
                                    );
                                } else {
                                    {
                                        rt::temp!(t, MessageBuilder);
                                        rt::ok!(error_i8_7::<9, Type, 15>(
                                            t.p(),
                                            rt::literal(b"size of \0"),
                                            type_,
                                            rt::literal(b" is not known.\0")
                                        ));
                                        t.live();
                                    }
                                }
                            }
                            rt::ok!(cpp_constant(ret, return_type, size_string));
                        } else if eq_str(
                            Callable::external_name(intrinsic as *const Callable),
                            c"%ClassHasMapConstant".as_ptr(),
                        ) {
                            let type_ = *VectorTypePtrAllocator::index_const(specialization_types, 0);
                            let class_type: *const ClassType = ClassType::dynamic_cast_2(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    report_error::<*const [i8; 54], *const [i8; 54]>(rt::literal(
                                        b"%ClassHasMapConstant must take a class type parameter\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            // If the class isn't actually used as the parameter to a TNode,
                            // then we can't rely on the class existing in C++ or being of the same
                            // type (e.g. it could be a template), so don't use the template CSA
                            // machinery for accessing the class' map.
                            if {
                                rt::temp!(t, basic_string<i8>);
                                !eq(AggregateType::name(class_type as *const AggregateType), {
                                    rt::ok!(Type::get_generated_t_node_type_name(t.p(), class_type as *const Type));
                                    t.live()
                                })
                            } {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    VisitResult::construct(ret, return_type, {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            c"false".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    });
                                }
                                return;
                            } else if GlobalContext::output_rust() {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, basic_string<i8>);
                                    VisitResult::construct(ret, return_type, {
                                        add_move_str(
                                            t_3.p(),
                                            {
                                                RustBorder::typed_function(
                                                    t_2.p(),
                                                    {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"ClassHasMapConstant".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    },
                                                    AggregateType::name(class_type as *const AggregateType),
                                                );
                                                t_2.live()
                                            },
                                            c"(state_)".as_ptr(),
                                        );
                                        t_3.live()
                                    });
                                }
                                return;
                            } else {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, basic_string<i8>);
                                    VisitResult::construct(ret, return_type, {
                                        add_move_str(
                                            t_3.p(),
                                            {
                                                add_move(
                                                    t_2.p(),
                                                    {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"CodeStubAssembler(state_).ClassHasMapConstant<".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    },
                                                    AggregateType::name(class_type as *const AggregateType),
                                                );
                                                t_2.live()
                                            },
                                            c">()".as_ptr(),
                                        );
                                        t_3.live()
                                    });
                                }
                                return;
                            }
                        } else if eq_str(
                            Callable::external_name(intrinsic as *const Callable),
                            c"%MinInstanceType".as_ptr(),
                        ) {
                            if VectorTypePtrAllocator::size(specialization_types) != 1 {
                                {
                                    report_error::<*const [i8; 51], *const [i8; 51]>(rt::literal(
                                        b"%MinInstanceType must take a single type parameter\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            let type_ = *VectorTypePtrAllocator::index_const(specialization_types, 0);
                            let class_type: *const ClassType = ClassType::dynamic_cast_2(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                                        b"%MinInstanceType must take a class type parameter\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            rt::local!(instance_types, PairStringBasicStringConstStringBasicStringConst);
                            rt::ok!(get_class_instance_type_range(instance_types, class_type));
                            let _instance_types = rt::guard(instance_types);
                            rt::ok!(cpp_constant(ret, return_type, &raw const (*instance_types).first));
                            return;
                        } else if eq_str(
                            Callable::external_name(intrinsic as *const Callable),
                            c"%MaxInstanceType".as_ptr(),
                        ) {
                            if VectorTypePtrAllocator::size(specialization_types) != 1 {
                                {
                                    report_error::<*const [i8; 51], *const [i8; 51]>(rt::literal(
                                        b"%MaxInstanceType must take a single type parameter\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            let type_ = *VectorTypePtrAllocator::index_const(specialization_types, 0);
                            let class_type: *const ClassType = ClassType::dynamic_cast_2(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                                        b"%MaxInstanceType must take a class type parameter\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            rt::local!(instance_types, PairStringBasicStringConstStringBasicStringConst);
                            rt::ok!(get_class_instance_type_range(instance_types, class_type));
                            let _instance_types = rt::guard(instance_types);
                            rt::ok!(cpp_constant(ret, return_type, &raw const (*instance_types).second));
                            return;
                        } else if eq_str(
                            Callable::external_name(intrinsic as *const Callable),
                            c"%RawConstexprCast".as_ptr(),
                        ) {
                            if VectorTypePtrAllocator::size(
                                &raw const (*Callable::signature(intrinsic as *const Callable)).parameter_types.types,
                            ) != 1
                                || VectorStringAllocator::size(&raw const constexpr_arguments) != 1
                            {
                                {
                                    report_error::<*const [i8; 67], *const [i8; 67]>(rt::literal(
                                        b"%RawConstexprCast must take a single parameter with constexpr type\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            if !((**(return_type as *const *const TypeVtable)).is_constexpr)(return_type) {
                                rt::local!(s, basic_stringstream);
                                basic_stringstream::construct(s);
                                let _s = rt::guard(s);
                                print_str(
                                    rt::ok!(print_type(
                                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        return_type
                                    )),
                                    c" return type for %RawConstexprCast is not constexpr".as_ptr(),
                                );
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    {
                                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                                            basic_stringstream::str(t.p(), s);
                                            t.live()
                                        });
                                        return rt::nothing();
                                    }
                                }
                            }
                            if GlobalContext::output_rust() {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    VisitResult::construct(ret, return_type, {
                                        rt::ok!(RustBorder::static_cast(
                                            t.p(),
                                            return_type,
                                            *VectorTypePtrAllocator::index_const(
                                                &raw const (*Callable::signature(intrinsic as *const Callable))
                                                    .parameter_types
                                                    .types,
                                                0
                                            ),
                                            VectorStringAllocator::index(&raw mut constexpr_arguments, 0)
                                        ));
                                        t.live()
                                    });
                                }
                                return;
                            }
                            rt::local!(result, basic_stringstream);
                            basic_stringstream::construct(result);
                            let _result = rt::guard(result);
                            {
                                rt::temp!(t, basic_string<i8>);
                                print_str(
                                    print_string(
                                        print_str(
                                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"static_cast<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::get_generated_type_name(t.p(), return_type));
                                            t.live()
                                        },
                                    ),
                                    c">(".as_ptr(),
                                );
                            }
                            print_string(
                                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                VectorStringAllocator::index(&raw mut constexpr_arguments, 0),
                            );
                            print_str(
                                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c")".as_ptr(),
                            );
                            {
                                rt::temp!(t, basic_string<i8>);
                                VisitResult::construct(ret, return_type, {
                                    basic_stringstream::str(t.p(), result);
                                    t.live()
                                });
                            }
                            return;
                        } else if eq_str(
                            Callable::external_name(intrinsic as *const Callable),
                            c"%IndexedFieldLength".as_ptr(),
                        ) {
                            let type_ = *VectorTypePtrAllocator::index_const(specialization_types, 0);
                            let class_type: *const ClassType = ClassType::dynamic_cast_2(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    report_error::<*const [i8; 53], *const [i8; 53]>(rt::literal(
                                        b"%IndexedFieldLength must take a class type parameter\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            let field: *const Field = {
                                rt::temp!(t, basic_string<i8>);
                                rt::ok!(AggregateType::lookup_field(class_type as *const AggregateType, {
                                    unquote_constexpr_string(
                                        t.p(),
                                        VectorStringAllocator::index(&raw mut constexpr_arguments, 0),
                                    );
                                    t.live()
                                }))
                            };
                            {
                                rt::temp!(t, VisitResult);
                                rt::ok!(Self::generate_array_length(
                                    ret,
                                    this,
                                    {
                                        VisitResult::construct_with_stack_range(t.p(), type_, argument_range);
                                        t.live()
                                    },
                                    field
                                ));
                            }
                            return;
                        } else if eq_str(Callable::external_name(intrinsic as *const Callable), c"%MakeLazy".as_ptr()) {
                            if TypeBase::is_struct_type(
                                *VectorTypePtrAllocator::index_const(specialization_types, 0) as *const TypeBase
                            ) {
                                {
                                    report_error::<*const [i8; 47], *const [i8; 47]>(rt::literal(
                                        b"%MakeLazy can't use macros that return structs\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            rt::local!(getter_name, basic_string<i8>);
                            unquote_constexpr_string(
                                getter_name,
                                VectorStringAllocator::index(&raw mut constexpr_arguments, 0),
                            );
                            let _getter_name = rt::guard(getter_name);
                            // Normally the parser would split namespace names for us, but we
                            // sidestepped it by putting the macro name in a string literal.
                            rt::local!(qualified_getter_name, QualifiedName);
                            QualifiedName::parse(
                                qualified_getter_name,
                                <basic_string<i8>>::to_string_view(getter_name),
                            );
                            let _qualified_getter_name = rt::guard(qualified_getter_name);
                            // converted_arguments contains all of the arguments to %MakeLazy. We're
                            // looking for a function that takes all but the first.
                            rt::scoped!(Arguments, arguments_to_getter = Arguments::new());
                            VectorVisitResult::insert_with_last_ptr___wrap_iter_ptr___wrap_iter_2(
                                &raw mut arguments_to_getter.parameters.base,
                                __wrap_iter::<*const VisitResult>::from_ptr(VectorVisitResult::begin(
                                    &raw mut arguments_to_getter.parameters.base,
                                )),
                                VectorVisitResult::begin(&raw mut converted_arguments).add(1),
                                VectorVisitResult::end(&raw mut converted_arguments),
                            );
                            let callable_macro: *mut Callable = {
                                rt::temp!(t, VectorDeclarablePtrAllocator);
                                rt::temp!(t_2, VectorTypePtrAllocator);
                                rt::ok!(Self::lookup_callable(
                                    this,
                                    qualified_getter_name,
                                    {
                                        rt::ok!(Declarations::lookup(t.p(), qualified_getter_name));
                                        t.live()
                                    },
                                    &raw const arguments_to_getter,
                                    {
                                        *t_2.p() = VectorTypePtrAllocator::new();
                                        t_2.live()
                                    }
                                ))
                            };
                            let getter: *mut Macro = Macro::dynamic_cast(callable_macro as *mut Declarable);
                            if getter.is_null() || Declarable::is_method(getter as *const Declarable) {
                                {
                                    report_error::<*const [i8; 65], *const [i8; 65]>(rt::literal(
                                        b"%MakeLazy expects a macro, not builtin or other type of callable\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            if !VectorLabelDeclaration::empty(
                                &raw const (*Callable::signature(getter as *const Callable)).labels,
                            ) {
                                {
                                    report_error::<*const [i8; 42], *const [i8; 42]>(rt::literal(
                                        b"%MakeLazy requires a macro with no labels\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            let object = (*Callable::signature(getter as *const Callable)).return_type;
                            if !((**(object as *const *const TypeVtable)).is_subtype_of)(
                                object,
                                *VectorTypePtrAllocator::index_const(specialization_types, 0),
                            ) {
                                {
                                    report_error_type::<32, *const Type, 12>(
                                        rt::literal(b"%MakeLazy expected return type \0"),
                                        *VectorTypePtrAllocator::index_const(specialization_types, 0),
                                        rt::literal(b" but found \0"),
                                        (*Callable::signature(getter as *const Callable)).return_type,
                                    );
                                    return rt::nothing();
                                };
                            }
                            if (*Callable::signature(getter as *const Callable)).implicit_count > 0 {
                                {
                                    report_error::<*const [i8; 55], *const [i8; 55]>(rt::literal(
                                        b"Implicit parameters are not yet supported in %MakeLazy\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            Macro::set_used(getter); // Prevent warnings about unused macros.
                            // Now that we've looked up the getter macro, we have to convert the
                            // arguments again, so that, for example, constexpr arguments can be
                            // coerced to non-constexpr types and put on the stack.

                            rt::scoped!(VectorVisitResult, converted_arguments_for_getter = VectorVisitResult::new());
                            let mut argument_range_for_getter: StackRange =
                                CfgAssembler::top_range(Self::assembler(this), 0);
                            rt::scoped!(
                                VectorStringAllocator,
                                constexpr_arguments_for_getter = VectorStringAllocator::new()
                            );
                            let mut arg_count: usize = 0;
                            for arg in rt::each(
                                VectorVisitResult::begin(&raw mut arguments_to_getter.parameters.base).__i,
                                VectorVisitResult::end(&raw mut arguments_to_getter.parameters.base).__i,
                            ) {
                                let to_type = *VectorTypePtrAllocator::index_const(
                                    Signature::types(Callable::signature(getter as *const Callable)),
                                    arg_count,
                                );
                                arg_count = arg_count.wrapping_add(1);
                                {
                                    rt::temp!(t, VisitResult);
                                    rt::ok!(Self::add_call_parameter(
                                        this,
                                        getter as *mut Callable,
                                        {
                                            VisitResult::construct_copy(t.p(), arg);
                                            t.live()
                                        },
                                        to_type,
                                        &raw mut converted_arguments_for_getter,
                                        &raw mut argument_range_for_getter,
                                        &raw mut constexpr_arguments_for_getter,
                                        /* inline_macro= */ false
                                    ));
                                }
                            }
                            // Now that the arguments are prepared, emit the instruction that consumes
                            // them.
                            rt::ok!(CfgAssembler::emit(
                                Self::assembler(this),
                                &mut rt::scoped(Instruction::new::<MakeLazyNodeInstruction>(
                                    &mut rt::scoped(MakeLazyNodeInstruction::new(
                                        getter,
                                        return_type,
                                        &mut rt::scoped(VectorStringAllocator::new_move(
                                            &raw mut constexpr_arguments_for_getter
                                        ))
                                        .0
                                    ))
                                    .0
                                ))
                                .0
                            ));
                            VisitResult::construct_with_stack_range(
                                ret,
                                return_type,
                                CfgAssembler::top_range(Self::assembler(this), 1),
                            );
                            return;
                        } else if eq_str(Callable::external_name(intrinsic as *const Callable), c"%FieldSlice".as_ptr())
                        {
                            let type_ = *VectorTypePtrAllocator::index_const(specialization_types, 0);
                            let class_type: *const ClassType = ClassType::dynamic_cast_2(type_ as *const TypeBase);
                            if class_type.is_null() {
                                {
                                    report_error::<*const [i8; 56], *const [i8; 56]>(rt::literal(
                                        b"The first type parameter to %FieldSlice must be a class\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            let field: *const Field = {
                                rt::temp!(t, basic_string<i8>);
                                rt::ok!(AggregateType::lookup_field(class_type as *const AggregateType, {
                                    unquote_constexpr_string(
                                        t.p(),
                                        VectorStringAllocator::index(&raw mut constexpr_arguments, 0),
                                    );
                                    t.live()
                                }))
                            };
                            let expected_slice_type: *const Type = if (*field).const_qualified {
                                rt::ok!(TypeOracle::get_const_slice_type((*field).name_and_type.type_))
                            } else {
                                rt::ok!(TypeOracle::get_mutable_slice_type((*field).name_and_type.type_))
                            };
                            let declared_slice_type = *VectorTypePtrAllocator::index_const(specialization_types, 1);
                            if expected_slice_type != declared_slice_type {
                                {
                                    rt::temp!(t, MessageBuilder);
                                    error::<*const [i8; 92], *const [i8; 92]>(t.p(), rt::literal(b"The second type parameter to %FieldSlice must be the precise slice type for the named field\0"));
                                    t.live();
                                }
                            }
                            rt::local!(ref_, LocationReference);
                            {
                                rt::temp!(t, VisitResult);
                                rt::ok!(Self::generate_field_reference(
                                    ref_,
                                    this,
                                    {
                                        VisitResult::construct_with_stack_range(t.p(), type_, argument_range);
                                        t.live()
                                    },
                                    field,
                                    class_type,
                                    /* treat_optional_as_indexed= */ true
                                ));
                            }
                            let _ref = rt::guard(ref_);
                            if !LocationReference::is_heap_slice(ref_) {
                                {
                                    report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                                        b"%FieldSlice expected an indexed or optional field\0",
                                    ));
                                    return rt::nothing();
                                };
                            }
                            VisitResult::construct_copy(ret, LocationReference::heap_slice(ref_));
                            return;
                        } else {
                            {
                                rt::temp!(t, VectorTypePtrAllocator);
                                rt::temp!(t_2, VectorStringAllocator);
                                rt::temp!(t_3, CallIntrinsicInstruction);
                                rt::temp!(t_4, Instruction);
                                rt::ok!(CfgAssembler::emit(Self::assembler(this), {
                                    *t_4.p() = Instruction::new::<CallIntrinsicInstruction>({
                                        CallIntrinsicInstruction::construct(
                                            t_3.p(),
                                            intrinsic,
                                            {
                                                VectorTypePtrAllocator::construct_copy_2(t.p(), specialization_types);
                                                t.live()
                                            },
                                            {
                                                VectorStringAllocator::construct_copy_3(
                                                    t_2.p(),
                                                    &raw const constexpr_arguments,
                                                );
                                                t_2.live()
                                            },
                                        );
                                        t_3.live()
                                    });
                                    t_4.live()
                                }));
                            }
                            let return_slot_count: usize = rt::ok!(lowered_slot_count(
                                (*Callable::signature(intrinsic as *const Callable)).return_type
                            ));
                            VisitResult::construct_with_stack_range(
                                ret,
                                return_type,
                                CfgAssembler::top_range(Self::assembler(this), return_slot_count),
                            );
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
        ret: *mut VisitResult,
        this: *mut Self,
        callable_name: *const QualifiedName,
        arguments: *mut Arguments,
        specialization_types: *const VectorTypePtrAllocator,
        is_tailcall: bool,
    ) {
        let callable: *mut Callable = {
            rt::temp!(t, VectorDeclarablePtrAllocator);
            rt::ok!(Self::lookup_callable(
                this,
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
            rt::temp!(t, optional_2<LocationReference, OptionalMoveBaseLocationReference>);
            rt::temp!(t_2, Arguments);
            rt::ok!(Self::generate_call_callable(
                ret,
                this,
                callable,
                {
                    optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_from_nullopt_t(
                        t.p(),
                        NULLOPT,
                    );
                    t.live()
                },
                {
                    Arguments::construct_copy(t_2.p(), arguments);
                    t_2.live()
                },
                specialization_types,
                is_tailcall
            ));
        }
    }

    pub unsafe fn visit_call_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut CallExpression,
        is_tailcall: bool,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        if eq_str(&raw const (*(*(*expr).callee).name).value, c"&".as_ptr())
            && VectorExpressionPtrAllocator_2::size(&raw const (*expr).arguments) == 1
        {
            let loc_expr: *mut LocationExpression = LocationExpression::dynamic_cast(
                *VectorExpressionPtrAllocator_2::index(&raw mut (*expr).arguments, 0) as *mut AstNode,
            );
            if !loc_expr.is_null() {
                rt::local!(ref_, LocationReference);
                rt::ok!(Self::get_location_reference(ref_, this, loc_expr as *mut Expression));
                let _ref = rt::guard(ref_);
                if LocationReference::is_heap_reference(ref_) {
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                            VisitResult::construct_copy(t.p(), LocationReference::heap_reference(ref_));
                            t.live()
                        }));
                    }
                    return;
                }
                if LocationReference::is_heap_slice(ref_) {
                    {
                        rt::temp!(t, VisitResult);
                        rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                            VisitResult::construct_copy(t.p(), LocationReference::heap_slice(ref_));
                            t.live()
                        }));
                    }
                    return;
                }
            }
            {
                report_error::<*const [i8; 35], *const [i8; 35]>(rt::literal(b"Unable to create a heap reference.\0"));
                return rt::nothing();
            };
        }
        rt::scoped!(Arguments, arguments = Arguments::new());
        rt::local!(name, QualifiedName);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            QualifiedName::construct_with_namespace_qualification(
                name,
                {
                    VectorStringAllocator::construct_copy_3(
                        t.p(),
                        &raw const (*(*expr).callee).namespace_qualification,
                    );
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*(*(*expr).callee).name).value);
                    t_2.live()
                },
            );
        }
        let _name = rt::guard(name);
        let mut specialization_types = rt::room!(VectorTypePtrAllocator);
        rt::ok!(TypeVisitor::compute_type_vector(
            &raw mut specialization_types,
            &raw const (*(*expr).callee).generic_arguments
        ));
        let _specialization_types = rt::guard(&raw mut specialization_types);
        let has_template_arguments: bool = !VectorTypePtrAllocator::empty(&raw const specialization_types);
        for arg in rt::values(
            VectorExpressionPtrAllocator_2::begin(&raw mut (*expr).arguments).__i,
            VectorExpressionPtrAllocator_2::end(&raw mut (*expr).arguments).__i,
        ) {
            {
                rt::temp!(t, VisitResult);
                VectorVisitResult::push_back_move_move_10(&raw mut arguments.parameters.base, {
                    rt::ok!(Self::visit_expression(t.p(), this, arg));
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, VectorLocalLabelBindingPtrAllocator);
            VectorLocalLabelBindingPtrAllocator::assign_move_vector_move(&raw mut arguments.labels, {
                rt::ok!(Self::labels_from_identifiers(t.p(), this, &raw const (*expr).labels));
                t.live()
            });
        }
        if !has_template_arguments
            && VectorStringAllocator::empty(&raw const (*name).namespace_qualification)
            && rt::ok!(Self::try_lookup_local_value(this, &raw const (*name).name)).to_bool()
        {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                    rt::ok!(Self::generate_pointer_call(
                        t.p(),
                        this,
                        (*expr).callee as *mut Expression,
                        &raw const arguments,
                        is_tailcall
                    ));
                    t.live()
                }));
            }
        } else {
            if GlobalContext::collect_language_server_data() {
                let callable: *mut Callable = {
                    rt::temp!(t, VectorDeclarablePtrAllocator);
                    rt::ok!(Self::lookup_callable(
                        this,
                        name,
                        {
                            rt::ok!(Declarations::lookup(t.p(), name));
                            t.live()
                        },
                        &raw const arguments,
                        &raw const specialization_types
                    ))
                };
                LanguageServerData::add_definition(
                    (*(*(*expr).callee).name).base.pos,
                    Declarable::identifier_position(callable as *const Declarable),
                );
            }
            if GlobalContext::collect_kythe_data() {
                let callable: *mut Callable = {
                    rt::temp!(t, VectorDeclarablePtrAllocator);
                    rt::ok!(Self::lookup_callable(
                        this,
                        name,
                        {
                            rt::ok!(Declarations::lookup(t.p(), name));
                            t.live()
                        },
                        &raw const arguments,
                        &raw const specialization_types
                    ))
                };
                let caller = *ContextualVariable::<CurrentCallable, *mut Callable>::get();
                KytheData::add_call(caller, (*(*(*expr).callee).name).base.pos, callable);
            }
            if eq_str(&raw const (*(*(*expr).callee).name).value, c"!".as_ptr())
                && VectorVisitResult::size(&raw const arguments.parameters.base) == 1
            {
                Self::propagate_bitfield_mark(
                    this,
                    *VectorExpressionPtrAllocator_2::index(&raw mut (*expr).arguments, 0),
                    expr as *const Expression,
                );
            }
            if eq_str(&raw const (*(*(*expr).callee).name).value, c"==".as_ptr())
                && VectorVisitResult::size(&raw const arguments.parameters.base) == 2
            {
                let object = VisitResult::type_(VectorVisitResult::index(&raw mut arguments.parameters.base, 0));
                if ((**(object as *const *const TypeVtable)).is_constexpr)(object) {
                    Self::propagate_bitfield_mark(
                        this,
                        *VectorExpressionPtrAllocator_2::index(&raw mut (*expr).arguments, 1),
                        expr as *const Expression,
                    );
                } else {
                    let object_2 = VisitResult::type_(VectorVisitResult::index(&raw mut arguments.parameters.base, 1));
                    if ((**(object_2 as *const *const TypeVtable)).is_constexpr)(object_2) {
                        Self::propagate_bitfield_mark(
                            this,
                            *VectorExpressionPtrAllocator_2::index(&raw mut (*expr).arguments, 0),
                            expr as *const Expression,
                        );
                    }
                }
            }
            {
                rt::temp!(t, Arguments);
                rt::temp!(t_2, VisitResult);
                rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                    rt::ok!(Self::generate_call_qualified_name(
                        t_2.p(),
                        this,
                        name,
                        {
                            Arguments::construct_copy(t.p(), &raw const arguments);
                            t.live()
                        },
                        &raw const specialization_types,
                        is_tailcall
                    ));
                    t_2.live()
                }));
            }
        }
    }

    pub unsafe fn visit_call_method_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut CallMethodExpression,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        rt::scoped!(Arguments, arguments = Arguments::new());
        rt::local!(method_name, basic_string<i8>);
        <basic_string<i8>>::construct_copy(method_name, &raw const (*(*(*expr).method).name).value);
        let _method_name = rt::guard(method_name);
        let mut specialization_types = rt::room!(VectorTypePtrAllocator);
        rt::ok!(TypeVisitor::compute_type_vector(
            &raw mut specialization_types,
            &raw const (*(*expr).method).generic_arguments
        ));
        let _specialization_types = rt::guard(&raw mut specialization_types);
        rt::local!(target, LocationReference);
        rt::ok!(Self::get_location_reference(target, this, (*expr).target));
        let _target = rt::guard(target);
        if !LocationReference::is_variable_access(target) {
            rt::local!(result, VisitResult);
            rt::ok!(Self::generate_fetch_from_location(result, this, target));
            let _result = rt::guard(result);
            {
                rt::temp!(t, VisitResult);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, LocationReference);
                LocationReference::assign_move(target, {
                    LocationReference::temporary_with_temporary(
                        t_3.p(),
                        {
                            VisitResult::construct_copy(t.p(), result);
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                c"this parameter".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
        }
        let target_type: *const AggregateType = optional::<*const AggregateType>::value_or_mut_aggregate_type(
            &mut Type::aggregate_supertype(*optional::<*const Type>::deref_mut_3(&mut rt::ok!(
                LocationReference::referenced_type(target)
            ))),
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        if target_type.is_null() {
            {
                report_error::<*const [i8; 49], *const [i8; 49]>(rt::literal(
                    b"target of method call not a struct or class type\0",
                ));
                return rt::nothing();
            };
        }
        for arg in rt::values(
            VectorExpressionPtrAllocator_2::begin(&raw mut (*expr).arguments).__i,
            VectorExpressionPtrAllocator_2::end(&raw mut (*expr).arguments).__i,
        ) {
            {
                rt::temp!(t, VisitResult);
                VectorVisitResult::push_back_move_move_10(&raw mut arguments.parameters.base, {
                    rt::ok!(Self::visit_expression(t.p(), this, arg));
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, VectorLocalLabelBindingPtrAllocator);
            VectorLocalLabelBindingPtrAllocator::assign_move_vector_move(&raw mut arguments.labels, {
                rt::ok!(Self::labels_from_identifiers(t.p(), this, &raw const (*expr).labels));
                t.live()
            });
        }
        let mut argument_types = rt::room!(VectorTypePtrAllocator);
        VisitResultVector::compute_type_vector(&raw mut argument_types, &raw const arguments.parameters);
        let _argument_types = rt::guard(&raw mut argument_types);
        let mut qualified_name = rt::room!(QualifiedName);
        {
            rt::temp!(t, basic_string<i8>);
            QualifiedName::construct(&raw mut qualified_name, {
                <basic_string<i8>>::construct_copy(t.p(), method_name);
                t.live()
            });
        }
        let _qualified_name = rt::guard(&raw mut qualified_name);
        let callable = rt::ok!(Self::lookup_method(
            this,
            method_name,
            target_type,
            &raw const arguments,
            &rt::scoped(VectorTypePtrAllocator::new()).0
        )) as *mut Callable;
        if GlobalContext::collect_language_server_data() {
            LanguageServerData::add_definition(
                (*(*(*expr).method).name).base.pos,
                Declarable::identifier_position(callable as *const Declarable),
            );
        }
        if GlobalContext::collect_kythe_data() {
            let caller = *ContextualVariable::<CurrentCallable, *mut Callable>::get();
            KytheData::add_call(caller, (*(*(*expr).method).name).base.pos, callable);
        }
        {
            rt::temp!(t, optional_2<LocationReference, OptionalMoveBaseLocationReference>);
            rt::temp!(t_2, Arguments);
            rt::temp!(t_3, VectorTypePtrAllocator);
            rt::temp!(t_4, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                rt::ok!(Self::generate_call_callable(
                    t_4.p(),
                    this,
                    callable,
                    {
                        optional_2::<LocationReference, OptionalMoveBaseLocationReference>::construct_from_v_ref(
                            t.p(),
                            target,
                        );
                        t.live()
                    },
                    {
                        Arguments::construct_copy(t_2.p(), &raw const arguments);
                        t_2.live()
                    },
                    {
                        *t_3.p() = VectorTypePtrAllocator::new();
                        t_3.live()
                    },
                    false
                ));
                t_4.live()
            }));
        }
    }

    pub unsafe fn visit_intrinsic_call_expression(
        ret: *mut VisitResult,
        this: *mut Self,
        expr: *mut IntrinsicCallExpression,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        rt::scoped!(Arguments, arguments = Arguments::new());
        let mut specialization_types = rt::room!(VectorTypePtrAllocator);
        rt::ok!(TypeVisitor::compute_type_vector(&raw mut specialization_types, &raw const (*expr).generic_arguments));
        let _specialization_types = rt::guard(&raw mut specialization_types);
        for arg in rt::values(
            VectorExpressionPtrAllocator_2::begin(&raw mut (*expr).arguments).__i,
            VectorExpressionPtrAllocator_2::end(&raw mut (*expr).arguments).__i,
        ) {
            {
                rt::temp!(t, VisitResult);
                VectorVisitResult::push_back_move_move_10(&raw mut arguments.parameters.base, {
                    rt::ok!(Self::visit_expression(t.p(), this, arg));
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, Arguments);
            rt::temp!(t_2, VisitResult);
            rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                rt::ok!(Self::generate_call(
                    t_2.p(),
                    this,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), &raw const (*(*expr).name).value);
                        t.live()
                    },
                    {
                        Arguments::construct_copy(t_3.p(), &raw const arguments);
                        t_3.live()
                    },
                    &raw const specialization_types,
                    false
                ));
                t_2.live()
            }));
        }
    }

    pub unsafe fn generate_branch(
        this: *mut Self,
        condition: *const VisitResult,
        true_block: *mut Block,
        false_block: *mut Block,
    ) {
        rt::ok!(CfgAssembler::branch(Self::assembler(this), true_block, false_block));
    }

    pub unsafe fn generate_bool_constant(ret: *mut VisitResult, this: *mut Self, constant: bool) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VisitResult);
            rt::ok!(Self::generate_implicit_convert(ret, this, rt::ok!(TypeOracle::get_bool_type()), {
                VisitResult::construct(t_2.p(), rt::ok!(TypeOracle::get_constexpr_bool_type()), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        if constant { c"true".as_ptr() } else { c"false".as_ptr() },
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
                t_2.live()
            }));
        }
    }

    pub unsafe fn generate_expression_branch(
        this: *mut Self,
        expression: *mut Expression,
        true_block: *mut Block,
        false_block: *mut Block,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, stack_scope = ImplementationVisitorStackScope::new(this));
        rt::local!(expression_result, VisitResult);
        rt::ok!(Self::visit_expression(expression_result, this, expression));
        let _expression_result = rt::guard(expression_result);
        {
            rt::temp!(t, VisitResult);
            rt::temp!(t_2, VisitResult);
            rt::temp!(t_3, VisitResult);
            VisitResult::assign_move(expression_result, {
                rt::ok!(ImplementationVisitorStackScope::yield_(t_3.p(), &raw mut stack_scope, {
                    rt::ok!(Self::generate_implicit_convert(t_2.p(), this, rt::ok!(TypeOracle::get_bool_type()), {
                        VisitResult::construct_copy(t.p(), expression_result);
                        t.live()
                    }));
                    t_2.live()
                }));
                t_3.live()
            });
        }
        rt::ok!(Self::generate_branch(this, expression_result, true_block, false_block));
    }

    pub unsafe fn generate_implicit_convert(
        ret: *mut VisitResult,
        this: *mut Self,
        destination_type: *const Type,
        source: *mut VisitResult,
    ) {
        rt::scoped!(ImplementationVisitorStackScope, scope = ImplementationVisitorStackScope::new(this));
        if VisitResult::type_(source) == rt::ok!(TypeOracle::get_never_type()) {
            {
                report_error::<*const [i8; 47], *const [i8; 47]>(rt::literal(
                    b"it is not allowed to use a value of type never\0",
                ));
                return rt::nothing();
            };
        }
        if destination_type == VisitResult::type_(source) {
            {
                rt::temp!(t, VisitResult);
                rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                    rt::ok!(Self::generate_copy(t.p(), this, source));
                    t.live()
                }));
            }
            return;
        }
        let mut from: optional<*const Type> =
            rt::ok!(TypeOracle::implicitly_convertable_from(destination_type, VisitResult::type_(source)));
        if from.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_3, [VisitResult; 1]);
                rt::temp!(t_4, Arguments);
                let mut t_5 = rt::room!([*const Type; 2]);
                rt::temp!(t_6, VectorTypePtrAllocator);
                rt::temp!(t_2, VisitResult);
                rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                    rt::ok!(Self::generate_call(
                        t_2.p(),
                        this,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                *FROM_CONSTEXPR_MACRO_NAME.p(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            {
                                let v = t_4.p();
                                VisitResultVector::construct(
                                    &raw mut (*v).parameters,
                                    initializer_list::<VisitResult> {
                                        __begin: {
                                            let a = t_3.p() as *mut VisitResult;
                                            VisitResult::construct_copy(a, source);
                                            t_3.live()
                                        } as *const VisitResult,
                                        __size: 1,
                                    },
                                );

                                (*v).labels = VectorLocalLabelBindingPtrAllocator::new();
                            }
                            t_4.live()
                        },
                        {
                            VectorTypePtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                t_6.p(),
                                initializer_list::<*const Type> {
                                    __begin: {
                                        t_5 = [destination_type, *optional::<*const Type>::deref_mut(&raw mut from)];
                                        &raw const t_5
                                    } as *const *const Type,
                                    __size: 2,
                                },
                            );
                            t_6.live()
                        },
                        false
                    ));
                    t_2.live()
                }));
            }
        } else if rt::ok!(is_assignable_from(destination_type, VisitResult::type_(source))) {
            if !VisitResult::is_on_stack(source) {
                if GlobalContext::output_rust() {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, VisitResult);
                        rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                            VisitResult::construct(t_2.p(), destination_type, {
                                rt::ok!(RustBorder::convert(
                                    t.p(),
                                    destination_type,
                                    VisitResult::type_(source),
                                    VisitResult::constexpr_value(source)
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, VisitResult);
                    rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                        VisitResult::construct(t_6.p(), destination_type, {
                            add_move_str(
                                t_5.p(),
                                {
                                    add_move(
                                        t_4.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_str_move(t_2.p(), c"CastIfEnumClass<".as_ptr(), {
                                                        rt::ok!(((**(destination_type as *const *const TypeVtable))
                                                            .get_constexpr_generated_type_name)(
                                                            t.p(),
                                                            destination_type
                                                        ));
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c">(".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        VisitResult::constexpr_value(source),
                                    );
                                    t_4.live()
                                },
                                c")".as_ptr(),
                            );
                            t_5.live()
                        });
                        t_6.live()
                    }));
                }
                return;
            } else {
                VisitResult::set_type(source, destination_type);
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(ImplementationVisitorStackScope::yield_(ret, &raw mut scope, {
                        rt::ok!(Self::generate_copy(t.p(), this, source));
                        t.live()
                    }));
                }
                return;
            }
        } else {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            let top_type: *const TopType = TopType::dynamic_cast(VisitResult::type_(source) as *const TypeBase);
            if !top_type.is_null() {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_string(
                        print_str(
                            rt::ok!(print_type(
                                print_str(
                                    (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                    c"undefined expression of type ".as_ptr()
                                ),
                                destination_type
                            )),
                            c": the ".as_ptr(),
                        ),
                        {
                            TopType::reason(t.p(), top_type);
                            t.live()
                        },
                    );
                }
            } else {
                rt::ok!(print_type(
                    print_str(
                        rt::ok!(print_type(
                            print_str(
                                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"cannot use expression of type ".as_ptr()
                            ),
                            VisitResult::type_(source)
                        )),
                        c" as a value of type ".as_ptr()
                    ),
                    destination_type
                ));
            }
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }

    pub unsafe fn generate_label_goto(
        this: *mut Self,
        label: *mut LocalLabel,
        mut arguments: optional<StackRange>,
    ) -> StackRange {
        rt::ok!(CfgAssembler::goto_with_preserved_slots(
            Self::assembler(this),
            (*label).block,
            if optional::<StackRange>::to_bool_2(&raw const arguments) {
                (*optional::<StackRange>::arrow_mut(&raw mut arguments)).size()
            } else {
                0
            }
        ))
    }

    pub unsafe fn labels_from_identifiers(
        ret: *mut VectorLocalLabelBindingPtrAllocator,
        this: *mut Self,
        names: *const VectorIdentifier_2,
    ) {
        *ret = VectorLocalLabelBindingPtrAllocator::new();
        let _result = rt::guard(ret);
        VectorLocalLabelBindingPtrAllocator::reserve_4(ret, VectorIdentifier_2::size(names));
        for name in rt::each(VectorIdentifier_2::begin_const(names).__i, VectorIdentifier_2::end_const(names).__i) {
            let label: *mut Binding<LocalLabel> = rt::ok!(Self::lookup_label(this, &raw const (**name).value));
            VectorLocalLabelBindingPtrAllocator::push_back_4(ret, label);
            // Link up labels in "otherwise" part of the call expression with
            // either the label in the signature of the calling macro or the label
            // block ofa surrounding "try".
            if GlobalContext::collect_language_server_data() {
                LanguageServerData::add_definition(
                    (**name).base.pos,
                    Binding::<LocalLabel>::declaration_position(label),
                );
            }
            // TODO(v8:12261): Might have to track KytheData here.
        }
        core::mem::forget(_result);
    }

    pub unsafe fn lower_parameter(
        this: *mut Self,
        type_: *const Type,
        parameter_name: *const basic_string<i8>,
        lowered_parameters: *mut Stack<basic_string<i8>>,
    ) -> StackRange {
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool() {
            let mut range: StackRange = Stack::<basic_string<i8>>::top_range(lowered_parameters, 0);
            let range_2: *const VectorField = rt::ok!(AggregateType::fields(
                *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
            ));
            for field in rt::each(VectorField::begin_const(range_2).__i, VectorField::end_const(range_2).__i) {
                let parameter_range: StackRange = {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::ok!(Self::lower_parameter(
                        this,
                        (*field).name_and_type.type_,
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), parameter_name, c".".as_ptr());
                                    t.live()
                                },
                                &raw const (*field).name_and_type.name,
                            );
                            t_2.live()
                        },
                        lowered_parameters
                    ))
                };
                StackRange::extend(&raw mut range, parameter_range);
            }
            range
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                Stack::<basic_string<i8>>::push(lowered_parameters, {
                    <basic_string<i8>>::construct_copy(t.p(), parameter_name);
                    t.live()
                });
            }
            Stack::<basic_string<i8>>::top_range(lowered_parameters, 1)
        }
    }

    pub unsafe fn lower_label_parameter(
        this: *mut Self,
        type_: *const Type,
        parameter_name: *const basic_string<i8>,
        lowered_parameters: *mut VectorStringAllocator,
    ) {
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool() {
            let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
                &raw mut struct_type
            ) as *const AggregateType));
            for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::ok!(Self::lower_label_parameter(
                        this,
                        (*field).name_and_type.type_,
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_move(
                                        t_2.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_str(t.p(), c"&((*".as_ptr(), parameter_name);
                                                    t.live()
                                                },
                                                c").".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        &raw const (*field).name_and_type.name,
                                    );
                                    t_2.live()
                                },
                                c")".as_ptr(),
                            );
                            t_4.live()
                        },
                        lowered_parameters
                    ));
                }
            }
        } else {
            VectorStringAllocator::push_back_string_basic_string(lowered_parameters, parameter_name);
        }
    }

    pub unsafe fn external_label_name(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        label_name: *const basic_string<i8>,
    ) {
        add_str(ret, c"label_".as_ptr(), label_name);
    }

    pub unsafe fn external_label_parameter_name(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        label_name: *const basic_string<i8>,
        i: usize,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_move(
                ret,
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"label_".as_ptr(), label_name);
                            t.live()
                        },
                        c"_parameter_".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    to_string_usize(t_3.p(), i);
                    t_3.live()
                },
            );
        }
    }

    pub unsafe fn external_parameter_name(ret: *mut basic_string<i8>, this: *mut Self, name: *const basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            add_move(
                ret,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"p_".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
            );
        }
    }
}

/// Determine if a callable should be considered as an overload.
pub unsafe fn is_compatible_signature(
    sig: *const Signature,
    types: *const VectorTypePtrAllocator,
    label_count: usize,
) -> bool {
    let mut i: __wrap_iter<*const *const Type> =
        VectorTypePtrAllocator::begin_const(&raw const (*sig).parameter_types.types)
            .add((*sig).implicit_count as isize);
    if VectorTypePtrAllocator::size(&raw const (*sig).parameter_types.types).wrapping_sub((*sig).implicit_count)
        > VectorTypePtrAllocator::size(types)
    {
        return false;
    }
    if VectorLabelDeclaration::size(&raw const (*sig).labels) != label_count {
        return false;
    }
    for current in
        rt::values(VectorTypePtrAllocator::begin_const(types).__i, VectorTypePtrAllocator::end_const(types).__i)
    {
        if eq_wrap_iter_wrap_iter::<*const Type>(
            i,
            VectorTypePtrAllocator::end_const(&raw const (*sig).parameter_types.types),
        ) {
            if !(*sig).parameter_types.var_args {
                return false;
            }
            if !rt::ok!(is_assignable_from(rt::ok!(TypeOracle::get_object_type()), current)) {
                return false;
            }
        } else if !rt::ok!(is_assignable_from(
            *__wrap_iter::<*const *const Type>::post_inc(&raw mut i, 0).deref(),
            current
        )) {
            return false;
        }
    }
    true
}

impl ImplementationVisitor {
    pub unsafe fn get_catch_block(this: *mut Self) -> optional<*mut Block> {
        let mut catch_block: optional<*mut Block> = optional::<*mut Block>::new_4();
        if {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(Self::try_lookup_label(this, {
                <basic_string<i8>>::construct_with_s(t.p(), *CATCH_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                t.live()
            }))
            .to_bool()
        } {
            catch_block = optional::<*mut Block>::from_v(CfgAssembler::new_block(
                Self::assembler(this),
                &mut rt::scoped(OptionalTypePtrStack::from_nullopt_t(NULLOPT)).0,
                true,
            ));
        }
        catch_block
    }

    pub unsafe fn generate_catch_block(this: *mut Self, mut catch_block: optional<*mut Block>) {
        if catch_block.to_bool() {
            let mut catch_handler: optional<*mut Binding<LocalLabel>> = {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(Self::try_lookup_label(this, {
                    <basic_string<i8>>::construct_with_s(t.p(), *CATCH_LABEL_NAME.p(), rt::zeroed!(allocator<i8>));
                    t.live()
                }))
            };
            // Reset the local scopes to prevent the macro calls below from using the
            // current catch handler.
            rt::local!(bindings_managers_scope, BindingsManagersScope);
            BindingsManagersScope::construct(bindings_managers_scope);
            let _bindings_managers_scope = rt::guard(bindings_managers_scope);
            if rt::ok!(CfgAssembler::current_block_is_complete(Self::assembler(this))) {
                CfgAssembler::bind(Self::assembler(this), *optional::<*mut Block>::deref_mut(&raw mut catch_block));
                {
                    rt::temp!(t, [basic_string<i8>; 1]);
                    rt::temp!(t_4, VectorStringAllocator);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_3, QualifiedName);
                    rt::temp!(t_6, Arguments);
                    rt::temp!(t_7, VectorTypePtrAllocator);
                    rt::temp!(t_2, VisitResult);
                    rt::ok!(Self::generate_call_qualified_name(
                        t_2.p(),
                        this,
                        {
                            QualifiedName::construct_with_namespace_qualification(
                                t_3.p(),
                                {
                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                        t_4.p(),
                                        initializer_list::<basic_string<i8>> {
                                            __begin: {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            }
                                                as *const basic_string<i8>,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_5.p(),
                                        c"GetAndResetPendingMessage".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_5.live()
                                },
                            );
                            t_3.live()
                        },
                        {
                            *t_6.p() = Arguments {
                                parameters: VisitResultVector::new(),
                                labels: VectorLocalLabelBindingPtrAllocator::new(),
                            };
                            t_6.live()
                        },
                        {
                            *t_7.p() = VectorTypePtrAllocator::new();
                            t_7.live()
                        },
                        false
                    ));
                    t_2.live();
                }
                rt::ok!(CfgAssembler::goto_with_preserved_slots(
                    Self::assembler(this),
                    (**optional::<*mut Binding<LocalLabel>>::deref_mut(&raw mut catch_handler)).base.block,
                    2
                ));
            } else {
                rt::local!(temp, CfgAssemblerScopedTemporaryBlock);
                CfgAssemblerScopedTemporaryBlock::construct(
                    temp,
                    Self::assembler(this),
                    *optional::<*mut Block>::deref_mut(&raw mut catch_block),
                );
                let _temp = rt::guard(temp);
                {
                    rt::temp!(t, [basic_string<i8>; 1]);
                    rt::temp!(t_2, VectorStringAllocator);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, QualifiedName);
                    rt::temp!(t_5, Arguments);
                    rt::temp!(t_6, VectorTypePtrAllocator);
                    rt::temp!(t_7, VisitResult);
                    rt::ok!(Self::generate_call_qualified_name(
                        t_7.p(),
                        this,
                        {
                            QualifiedName::construct_with_namespace_qualification(
                                t_4.p(),
                                {
                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                        t_2.p(),
                                        initializer_list::<basic_string<i8>> {
                                            __begin: {
                                                let a = t.p() as *mut basic_string<i8>;
                                                <basic_string<i8>>::construct_with_s(
                                                    a,
                                                    *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            }
                                                as *const basic_string<i8>,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_3.p(),
                                        c"GetAndResetPendingMessage".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                },
                            );
                            t_4.live()
                        },
                        {
                            *t_5.p() = Arguments {
                                parameters: VisitResultVector::new(),
                                labels: VectorLocalLabelBindingPtrAllocator::new(),
                            };
                            t_5.live()
                        },
                        {
                            *t_6.p() = VectorTypePtrAllocator::new();
                            t_6.live()
                        },
                        false
                    ));
                    t_7.live();
                }
                rt::ok!(CfgAssembler::goto_with_preserved_slots(
                    Self::assembler(this),
                    (**optional::<*mut Binding<LocalLabel>>::deref_mut(&raw mut catch_handler)).base.block,
                    2
                ));
            }
        }
    }

    pub unsafe fn visit_all_declarables(this: *mut Self) {
        rt::local!(current_callable, ContextualVariableScope<CurrentCallable, *mut Callable>);
        ContextualVariableScope::<CurrentCallable, *mut Callable>::construct_from_mutrtcvoid(
            current_callable,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        let _current_callable = rt::guard(current_callable);
        let all_declarables: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
        // This has to be an index-based loop because all_declarables can be extended
        // during the loop.
        let mut i: usize = 0;
        while i < VectorDeclarableUniquePtrAllocator::size(all_declarables) {
            'tried: {
                'caught: {
                    rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
                    rt::ok!(
                        Self::visit_declarable(
                            this,
                            (*VectorDeclarableUniquePtrAllocator::index_const(all_declarables, i)).get(),
                            optional::<SourceId>::new()
                        ),
                        break 'caught
                    );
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
        (*this).output_type = OutputType::CCDebug;
        let cc_debug_macros: *const VectorTorqueMacro = GlobalContext::all_macros_for_cc_debug_output();
        let mut i: usize = 0;
        while i < VectorTorqueMacro::size(cc_debug_macros) {
            'tried: {
                'caught: {
                    rt::tried!(c"N2v88internal6torque22TorqueAbortCompilationE");
                    rt::ok!(
                        Self::visit_declarable(
                            this,
                            (*VectorTorqueMacro::index_const(cc_debug_macros, i)).first as *mut Declarable,
                            optional::<SourceId>::from_v_2(
                                (*VectorTorqueMacro::index_const(cc_debug_macros, i)).second
                            )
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
        (*this).output_type = OutputType::CSA;
    }

    pub unsafe fn visit_declarable(this: *mut Self, declarable: *mut Declarable, mut file: optional<SourceId>) {
        rt::local!(current_scope, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
            current_scope,
            Declarable::parent_scope(declarable),
        );
        let _current_scope = rt::guard(current_scope);
        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            current_source_position,
            &mut Declarable::position(declarable),
        );
        let _current_source_position = rt::guard(current_source_position);
        rt::local!(current_file_streams, ContextualVariableScope<CurrentFileStreams, *mut PerFileStreams>);
        ContextualVariableScope::<CurrentFileStreams, *mut PerFileStreams>::construct_6(
            current_file_streams,
            GlobalContext::generated_per_file(if file.to_bool() {
                *optional::<SourceId>::deref_mut(&raw mut file)
            } else {
                Declarable::position(declarable).source
            }),
        );
        let _current_file_streams = rt::guard(current_file_streams);
        let callable: *mut Callable = Callable::dynamic_cast(declarable);
        if !callable.is_null() {
            if !Callable::should_generate_external_code(callable, (*this).output_type) {
                *ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::get() =
                    std::ptr::null_mut::<PerFileStreams>();
            }
        }
        match Declarable::kind(declarable) {
            DeclarableKind::ExternMacro => {}
            DeclarableKind::TorqueMacro => {
                rt::ok!(Self::visit_torque_macro(this, TorqueMacro::cast(declarable)));
            }
            DeclarableKind::Method => {
                rt::ok!(Self::visit_method(this, Method::cast(declarable)));
            }
            DeclarableKind::Builtin => {
                rt::ok!(Self::visit_builtin(this, Builtin::cast(declarable)));
            }
            DeclarableKind::TypeAlias => {
                rt::ok!(Self::visit_type_alias(this, TypeAlias::cast(declarable)));
            }
            DeclarableKind::NamespaceConstant => {
                rt::ok!(Self::visit_namespace_constant(this, NamespaceConstant::cast(declarable)));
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

pub unsafe fn machine_type_string(ret: *mut basic_string<i8>, type_: *const Type) {
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_smi_type())) {
        <basic_string<i8>>::construct_with_s(ret, c"MachineType::TaggedSigned()".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_heap_object_type())) {
        <basic_string<i8>>::construct_with_s(ret, c"MachineType::TaggedPointer()".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_tagged_type())) {
        <basic_string<i8>>::construct_with_s(ret, c"MachineType::AnyTagged()".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            ret,
            {
                add_str_move(t_2.p(), c"MachineTypeOf<".as_ptr(), {
                    rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
                    t.live()
                });
                t_2.live()
            },
            c">::value".as_ptr(),
        );
    }
}

impl ImplementationVisitor {
    pub unsafe fn generate_builtin_definitions_and_interface_descriptors(
        this: *mut Self,
        output_directory: *const basic_string<i8>,
    ) {
        rt::local!(builtin_definitions, basic_stringstream);
        basic_stringstream::construct(builtin_definitions);
        let _builtin_definitions = rt::guard(builtin_definitions);
        rt::local!(builtin_definitions_file_name, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            builtin_definitions_file_name,
            c"builtin-definitions.h".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _builtin_definitions_file_name = rt::guard(builtin_definitions_file_name);
        // This file contains plain interface descriptor definitions and has to be
        // included in the middle of interface-descriptors.h. Thus it is not a normal
        // header file and uses the .inc suffix instead of the .h suffix.
        rt::local!(interface_descriptors, basic_stringstream);
        basic_stringstream::construct(interface_descriptors);
        let _interface_descriptors = rt::guard(interface_descriptors);
        rt::local!(interface_descriptors_file_name, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            interface_descriptors_file_name,
            c"interface-descriptors.inc".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _interface_descriptors_file_name = rt::guard(interface_descriptors_file_name);
        {
            rt::local!(builtin_definitions_include_guard, utils::IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                utils::IncludeGuardScope::construct(
                    builtin_definitions_include_guard,
                    (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), builtin_definitions_file_name);
                        t.live()
                    },
                );
            }
            let _builtin_definitions_include_guard = rt::guard(builtin_definitions_include_guard);
            print_str(
                (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n#define BUILTIN_LIST_FROM_TORQUE(CPP, TFJ_TSA, TFJ, TFC_TSA, TFC, TFS, TFH, ASM) \\\n".as_ptr(),
            );
            {
                let range: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
                for declarable in rt::each(
                    VectorDeclarableUniquePtrAllocator::begin_const(range).__i,
                    VectorDeclarableUniquePtrAllocator::end_const(range).__i,
                ) {
                    let builtin: *mut Builtin = Builtin::dynamic_cast((*declarable).get());
                    if builtin.is_null() || Callable::is_external(builtin as *const Callable) {
                        continue;
                    }
                    if Builtin::is_stub(builtin) {
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"TFC(".as_ptr(),
                                    ),
                                    Callable::external_name(builtin as *const Callable),
                                ),
                                c", ".as_ptr(),
                            ),
                            Callable::external_name(builtin as *const Callable),
                        );
                        if !Builtin::has_custom_interface_descriptor(builtin) {
                            let mut descriptor_name = rt::room!(basic_string<i8>);
                            add_str_string(
                                &raw mut descriptor_name,
                                Callable::external_name(builtin as *const Callable),
                                c"Descriptor".as_ptr(),
                            );
                            let _descriptor_name = rt::guard(&raw mut descriptor_name);
                            let has_context_parameter: bool = rt::ok!(Signature::has_context_parameter(
                                Callable::signature(builtin as *const Callable)
                            ));
                            let first_non_context_parameter = if has_context_parameter { 1i32 } else { 0i32 } as usize;
                            rt::local!(return_types, VectorTypePtrAllocator);
                            rt::ok!(lower_type(
                                return_types,
                                (*Callable::signature(builtin as *const Callable)).return_type
                            ));
                            let _return_types = rt::guard(return_types);
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                (interface_descriptors as *mut u8)
                                                    .add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
                                                c"class ".as_ptr(),
                                            ),
                                            &raw const descriptor_name,
                                        ),
                                        c" : public StaticCallInterfaceDescriptor<".as_ptr(),
                                    ),
                                    &raw const descriptor_name,
                                ),
                                c"> {\n".as_ptr(),
                            );
                            print_str(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c" public:\n".as_ptr(),
                            );
                            // Currently, no torque-defined builtins are directly exposed to
                            // objects inside the sandbox via the code pointer table.
                            print_str(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"  INTERNAL_DESCRIPTOR()\n".as_ptr(),
                            );
                            print_str(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"  SANDBOXING_MODE(kSandboxed)\n".as_ptr(),
                            );
                            if has_context_parameter {
                                print_str(
                                    (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"  DEFINE_RESULT_AND_PARAMETERS(".as_ptr(),
                                );
                            } else {
                                print_str(
                                    (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"  DEFINE_RESULT_AND_PARAMETERS_NO_CONTEXT(".as_ptr(),
                                );
                            }
                            basic_ostream::shl_usize(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                VectorTypePtrAllocator::size(return_types),
                            );
                            {
                                let mut i = first_non_context_parameter;
                                while i < VectorIdentifier_2::size(Callable::parameter_names(
                                    builtin as *const Callable,
                                )) {
                                    let parameter = *VectorIdentifier_2::index_const(
                                        Callable::parameter_names(builtin as *const Callable),
                                        i,
                                    );
                                    {
                                        rt::temp!(t, basic_string<i8>);
                                        print_string(
                                            print_str(
                                                (interface_descriptors as *mut u8)
                                                    .add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
                                                c", k".as_ptr(),
                                            ),
                                            {
                                                camelify_string(t.p(), &raw const (*parameter).value);
                                                t.live()
                                            },
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            print_str(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c")\n".as_ptr(),
                            );
                            print_str(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"  DEFINE_RESULT_AND_PARAMETER_TYPES(".as_ptr(),
                            );
                            rt::ok!(print_comma_separated_list_list_type::<
                                Option<unsafe fn(*mut basic_string<i8>, *const Type)>,
                            >(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                return_types,
                                Some(machine_type_string)
                            ));
                            let mut is_first: bool = VectorTypePtrAllocator::empty(return_types);
                            {
                                let mut i = first_non_context_parameter;
                                while i < VectorIdentifier_2::size(Callable::parameter_names(
                                    builtin as *const Callable,
                                )) {
                                    let type_ = *VectorTypePtrAllocator::index_const(
                                        &raw const (*Callable::signature(builtin as *const Callable))
                                            .parameter_types
                                            .types,
                                        i,
                                    );
                                    {
                                        rt::temp!(t, basic_string<i8>);
                                        print_string(
                                            print_str(
                                                (interface_descriptors as *mut u8)
                                                    .add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
                                                if is_first { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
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
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c")\n".as_ptr(),
                            );
                            print_str(
                                print_string(
                                    print_str(
                                        (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"  DECLARE_DEFAULT_DESCRIPTOR(".as_ptr(),
                                    ),
                                    &raw const descriptor_name,
                                ),
                                c")\n".as_ptr(),
                            );
                            print_str(
                                (interface_descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"};\n\n".as_ptr(),
                            );
                        }
                    } else {
                        print_string(
                            print_str(
                                (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"TFJ(".as_ptr(),
                            ),
                            Callable::external_name(builtin as *const Callable),
                        );
                        if Builtin::is_var_args_java_script(builtin) {
                            print_str(
                                (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c", kDontAdaptArgumentsSentinel".as_ptr(),
                            );
                        } else {
                            // FixedArg javascript builtins need to offer the parameter
                            // count.
                            let parameter_count =
                                Signature::explicit_count(Callable::signature(builtin as *const Callable)) as i32;
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(
                                        (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c", JSParameterCount(".as_ptr(),
                                    ),
                                    parameter_count,
                                ),
                                c")".as_ptr(),
                            );
                            // And the receiver is explicitly declared.
                            print_str(
                                (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c", kReceiver".as_ptr(),
                            );
                            let mut i = (*Callable::signature(builtin as *const Callable)).implicit_count;
                            while i < VectorIdentifier_2::size(Callable::parameter_names(builtin as *const Callable)) {
                                let parameter = *VectorIdentifier_2::index_const(
                                    Callable::parameter_names(builtin as *const Callable),
                                    i,
                                );
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    print_string(
                                        print_str(
                                            (builtin_definitions as *mut u8)
                                                .add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c", k".as_ptr(),
                                        ),
                                        {
                                            camelify_string(t.p(), &raw const (*parameter).value);
                                            t.live()
                                        },
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                    print_str(
                        (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                            as *mut basic_ostream,
                        c") \\\n".as_ptr(),
                    );
                }
            }
            print_str(
                (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            print_str(
                (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define TORQUE_FUNCTION_POINTER_TYPE_TO_BUILTIN_MAP(V) \\\n".as_ptr(),
            );
            {
                let range: *const VectorBuiltinPointerType = TypeOracle::all_builtin_pointer_types();
                for type_ in rt::values(
                    VectorBuiltinPointerType::begin_const(range).__i,
                    VectorBuiltinPointerType::end_const(range).__i,
                ) {
                    let example_builtin: *mut Builtin = Declarations::find_some_internal_builtin_with_type(type_);
                    if example_builtin.is_null() {
                        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                            current_source_position,
                            &mut SourcePosition {
                                source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
                                start: LineAndColumn::invalid(),
                                end: LineAndColumn::invalid(),
                            },
                        );
                        let _current_source_position = rt::guard(current_source_position);
                        {
                            report_error_i8_6::<39, BuiltinPointerType, 2>(
                                rt::literal(b"unable to find any builtin with type \"\0"),
                                type_,
                                rt::literal(b"\"\0"),
                            );
                            return rt::nothing();
                        };
                    }
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(
                                        (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"  V(".as_ptr(),
                                    ),
                                    BuiltinPointerType::function_pointer_type_id(type_),
                                ),
                                c",".as_ptr(),
                            ),
                            Callable::external_name(example_builtin as *const Callable),
                        ),
                        c")\\\n".as_ptr(),
                    );
                }
            }
            print_str(
                (builtin_definitions as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        builtin_definitions_file_name,
                    );
                    t_2.live()
                },
                {
                    basic_stringstream::str(t_3.p(), builtin_definitions);
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        interface_descriptors_file_name,
                    );
                    t_2.live()
                },
                {
                    basic_stringstream::str(t_3.p(), interface_descriptors);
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

pub unsafe fn to_string(ret: *mut basic_string<i8>, type_: FieldSectionType) {
    match type_ {
        FieldSectionType::NoSection => {
            <basic_string<i8>>::construct_with_s(ret, c"NoSection".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        FieldSectionType::WeakSection => {
            <basic_string<i8>>::construct_with_s(ret, c"WeakFields".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        FieldSectionType::StrongSection => {
            <basic_string<i8>>::construct_with_s(ret, c"StrongFields".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        FieldSectionType::ScalarSection => {
            <basic_string<i8>>::construct_with_s(ret, c"ScalarFields".as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldOffsetsGenerator {
    pub vptr: *const rt::Table,
    pub type_: *const ClassType,
    pub current_section: FieldSectionType,
    pub completed_sections: Flags<FieldSectionType, u32>,
    pub is_finished: bool,
    pub header_size_emitted: bool,
}

impl FieldOffsetsGenerator {
    #[inline]
    pub unsafe fn new(type_: *const ClassType) -> Self {
        Self {
            vptr: &raw const FIELD_OFFSETS_GENERATOR_VTABLE.0.0.slots as *const rt::Table,
            type_,
            current_section: FieldSectionType::NoSection,
            completed_sections: <Flags<FieldSectionType, u32>>::from_flag_field_section_type(
                FieldSectionType::NoSection,
            ),
            is_finished: false,
            header_size_emitted: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const FIELD_OFFSETS_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        check!((*this).is_finished, c"is_finished_");
    }

    #[inline]
    pub unsafe fn record_offset_for(this: *mut Self, f: *const Field) {
        check!(!(*this).is_finished, c"!is_finished_");
        rt::ok!(Self::update_section(this, f));
        // Emit HEADER_SIZE before any indexed field.
        if OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*f).index.base.base.base.base.base)
            && !(*this).header_size_emitted
        {
            {
                rt::temp!(t, basic_string<i8>);
                ClassFieldOffsetGenerator::write_marker(this as *mut ClassFieldOffsetGenerator, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"kHeaderSize".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            (*this).header_size_emitted = true;
        }
        // For variable-indexed fields we don't know statically how much space the
        // field takes, so report it as zero. For constant-indexed fields with a
        // literal length (e.g. padding[5]) we can compute the size as the literal
        // multiplied by the element size.
        rt::local!(size_string, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(size_string, c"0".as_ptr(), rt::zeroed!(allocator<i8>));
        let _size_string = rt::guard(size_string);
        if !OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*f).index.base.base.base.base.base) {
            let mut field_size: usize = 0;
            {
                rt::temp!(t, TupleStringBasicStringUsize);
                rt::ok!(Field::get_field_size_information(t.p(), f));
                let a = t.live();
                TupleStringRefUsize::assign_tuple::<basic_string<i8>>(
                    &mut tie::<*mut usize, *mut basic_string<i8>>(&raw mut field_size, size_string),
                    a,
                );
            }
        } else if (*f).index_is_constant {
            let literal: *mut IntegerLiteralExpression = IntegerLiteralExpression::dynamic_cast(
                (*optional::<ClassFieldIndexInfo>::arrow(&raw const (*f).index)).expr as *mut AstNode,
            );
            if !literal.is_null() {
                let mut count: optional<i32> = (*literal).value.try_to_i32();
                if count.to_bool() {
                    let mut element_size: usize = 0;
                    rt::local!(element_size_string, basic_string<i8>);
                    <basic_string<i8>>::construct(element_size_string);
                    let _element_size_string = rt::guard(element_size_string);
                    {
                        rt::temp!(t, TupleStringBasicStringUsize);
                        rt::ok!(Field::get_field_size_information(t.p(), f));
                        let a = t.live();
                        TupleStringRefUsize::assign_tuple::<basic_string<i8>>(
                            &mut tie::<*mut usize, *mut basic_string<i8>>(&raw mut element_size, element_size_string),
                            a,
                        );
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_5, basic_string<i8>);
                        <basic_string<i8>>::assign_move(size_string, {
                            add_move_str(
                                t_5.p(),
                                {
                                    add_move(
                                        t_4.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_str_move(t_2.p(), c"(".as_ptr(), {
                                                        string::to_string(
                                                            t.p(),
                                                            *optional::<i32>::deref_mut(&raw mut count),
                                                        );
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c" * ".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        element_size_string,
                                    );
                                    t_4.live()
                                },
                                c")".as_ptr(),
                            );
                            t_5.live()
                        });
                    }
                }
            }
        }
        if (*f).offset.base.base.base.base.base.has_value() {
            ClassFieldOffsetGenerator::write_field(this as *mut ClassFieldOffsetGenerator, f, size_string);
        } else {
            rt::ok!(ClassFieldOffsetGenerator::write_field_offset_getter(this as *mut ClassFieldOffsetGenerator, f));
        }
    }

    #[inline]
    pub unsafe fn finish(this: *mut Self) {
        Self::end(this, (*this).current_section);
        if bitand_4::<FieldSectionType, u32>((*this).completed_sections, FieldSectionType::WeakSection).not_3() {
            Self::begin(this, FieldSectionType::WeakSection);
            Self::end(this, FieldSectionType::WeakSection);
        }
        if bitand_4::<FieldSectionType, u32>((*this).completed_sections, FieldSectionType::StrongSection).not_3() {
            Self::begin(this, FieldSectionType::StrongSection);
            Self::end(this, FieldSectionType::StrongSection);
        }
        (*this).is_finished = true;
        // In the presence of indexed fields, we already emitted HEADER_SIZE before
        // the indexed field.
        if !ClassType::is_shape((*this).type_) && !(*this).header_size_emitted {
            {
                rt::temp!(t, basic_string<i8>);
                ClassFieldOffsetGenerator::write_marker(this as *mut ClassFieldOffsetGenerator, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"kHeaderSize".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
        if !ClassType::is_abstract((*this).type_) && rt::ok!(ClassType::has_static_size((*this).type_)) {
            {
                rt::temp!(t, basic_string<i8>);
                ClassFieldOffsetGenerator::write_marker(this as *mut ClassFieldOffsetGenerator, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"kSize".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn get_section_for(this: *mut Self, f: *const Field) -> FieldSectionType {
        let field_type = (*f).name_and_type.type_;
        if field_type == rt::ok!(TypeOracle::get_void_type()) {
            // Allow void type for marker constants of size zero.
            return (*this).current_section;
        }
        let mut struct_contents: Flags<ClassificationFlag, i32> =
            <Flags<ClassificationFlag, i32>>::from_flag_classification_flag(ClassificationFlag::Empty);
        let mut field_as_struct: optional<*const StructType> = Type::struct_supertype(field_type);
        if field_as_struct.to_bool() {
            struct_contents = rt::ok!(StructType::classify_contents(*optional::<*const StructType>::deref_mut(
                &raw mut field_as_struct
            )));
        }
        if bitand_4::<ClassificationFlag, i32>(struct_contents, ClassificationFlag::StrongTagged).to_i32() != 0
            && bitand_4::<ClassificationFlag, i32>(struct_contents, ClassificationFlag::WeakTagged).to_i32() != 0
        {
            // It's okay for a struct to contain both strong and weak data. We'll just
            // treat the whole thing as weak. This is required for DescriptorEntry.
            <Flags<ClassificationFlag, i32>>::bitand_assign_flags_3(
                &raw mut struct_contents,
                <Flags<ClassificationFlag, i32>>::from_flag_classification_flag(ClassificationFlag::StrongTagged)
                    .bitnot_3(),
            );
        }
        let struct_contains_tagged_fields =
            bitand_4::<ClassificationFlag, i32>(struct_contents, ClassificationFlag::StrongTagged).to_i32() != 0
                || bitand_4::<ClassificationFlag, i32>(struct_contents, ClassificationFlag::WeakTagged).to_i32() != 0;
        if struct_contains_tagged_fields
            && bitand_4::<ClassificationFlag, i32>(struct_contents, ClassificationFlag::Untagged).to_i32() != 0
        {
            // We can't declare what section a struct goes in if it has multiple
            // categories of data within.
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error::<*const [i8; 90], *const [i8; 90]>(t.p(), rt::literal(b"Classes do not support fields which are structs containing both tagged and untagged data.\0"));
                        t.live()
                    },
                    (*f).pos,
                );
            }
        }
        if (((**(field_type as *const *const TypeVtable)).is_subtype_of)(
            field_type,
            rt::ok!(TypeOracle::get_strong_tagged_type()),
        ) || struct_contents.eq_3(ClassificationFlag::StrongTagged))
            && !(*f).custom_weak_marking
        {
            FieldSectionType::StrongSection
        } else if ((**(field_type as *const *const TypeVtable)).is_subtype_of)(
            field_type,
            rt::ok!(TypeOracle::get_tagged_type()),
        ) || struct_contains_tagged_fields
        {
            FieldSectionType::WeakSection
        } else {
            FieldSectionType::ScalarSection
        }
    }

    #[inline]
    pub unsafe fn update_section(this: *mut Self, f: *const Field) {
        let type_: FieldSectionType = rt::ok!(Self::get_section_for(this, f));
        if (*this).current_section == type_ {
            return;
        }
        if is_pointer_section(type_) {
            if bitand_4::<FieldSectionType, u32>((*this).completed_sections, type_).to_u32() != 0 {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
                                                c"cannot declare field ".as_ptr(),
                                            ),
                                            &raw const (*f).name_and_type.name,
                                        ),
                                        c" in class ".as_ptr(),
                                    ),
                                    AggregateType::name((*this).type_ as *const AggregateType),
                                ),
                                c", because section ".as_ptr(),
                            ),
                            {
                                to_string(t.p(), type_);
                                t.live()
                            },
                        ),
                        c" to which it belongs has already been finished.".as_ptr(),
                    );
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error::<*mut basic_string<i8>, basic_string<i8>>(t_2.p(), {
                                basic_stringstream::str(t.p(), s);
                                t.live()
                            });
                            t_2.live()
                        },
                        (*f).pos,
                    );
                }
            }
        }
        Self::end(this, (*this).current_section);
        (*this).current_section = type_;
        Self::begin(this, (*this).current_section);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self, type_: FieldSectionType) {
        if !is_pointer_section(type_) {
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            ClassFieldOffsetGenerator::write_marker(this as *mut ClassFieldOffsetGenerator, {
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(t_2.p(), c"kStartOf".as_ptr(), {
                            to_string(t.p(), type_);
                            t.live()
                        });
                        t_2.live()
                    },
                    c"Offset".as_ptr(),
                );
                t_3.live()
            });
        }
    }

    #[inline]
    pub unsafe fn end(this: *mut Self, type_: FieldSectionType) {
        if !is_pointer_section(type_) {
            return;
        }
        <Flags<FieldSectionType, u32>>::bitor_assign(&raw mut (*this).completed_sections, type_);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            ClassFieldOffsetGenerator::write_marker(this as *mut ClassFieldOffsetGenerator, {
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(t_2.p(), c"kEndOf".as_ptr(), {
                            to_string(t.p(), type_);
                            t.live()
                        });
                        t_2.live()
                    },
                    c"Offset".as_ptr(),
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
    pub write_field: unsafe fn(*mut FieldOffsetsGenerator, *const Field, *const basic_string<i8>),
    pub write_field_offset_getter: unsafe fn(*mut FieldOffsetsGenerator, *const Field),
    pub write_marker: unsafe fn(*mut FieldOffsetsGenerator, *const basic_string<i8>),
    pub destroy: unsafe fn(*mut FieldOffsetsGenerator),
    pub delete: unsafe fn(*mut FieldOffsetsGenerator),
}

impl rt::Destroy for FieldOffsetsGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldOffsetsGenerator) { FieldOffsetsGenerator::destroy(this) }
}

pub static FIELD_OFFSETS_GENERATOR_VTABLE: rt::Const<(rt::VTable<FieldOffsetsGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FIELD_OFFSETS_GENERATOR_TYPE_INFO.p(),
        slots: FieldOffsetsGeneratorVtable {
            write_field: |p0, p1, p2| rt::pure_virtual(),
            write_field_offset_getter: |p0, p1| rt::pure_virtual(),
            write_marker: |p0, p1| rt::pure_virtual(),
            destroy: FieldOffsetsGenerator::destroy,
            delete: |p0| unsafe {
                FieldOffsetsGenerator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ImplementationVisitor {
    pub unsafe fn generate_bit_fields(this: *mut Self, output_directory: *const basic_string<i8>) {
        // Cross-check the hand-written C++ `base::BitField<...>` typedefs named by
        // each `bitfield struct`'s `@cppScope('Class[::Inner]')` annotation against
        // the offsets and widths Torque computes from the .tq decl. All checks live
        // in a single TorqueGeneratedBitFieldAsserts class in bit-field-asserts.cc;
        // classes whose typedefs are private grant it access with a friend
        // declaration. Bitfield structs without @cppScope have no C++ counterpart.
        let file_name: *const i8 = c"bit-field-asserts.cc".as_ptr();
        rt::local!(cc_contents, basic_stringstream);
        basic_stringstream::construct(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        {
            rt::local!(headers, SetStringString);
            SetStringString::construct(headers);
            let _headers = rt::guard(headers);
            {
                let range: *const VectorBitFieldStructType = TypeOracle::get_bit_field_struct_types();
                for type_ in rt::each(
                    VectorBitFieldStructType::begin_const(range).__i,
                    VectorBitFieldStructType::end_const(range).__i,
                ) {
                    if !OptionalStorageBaseStringBasicString::has_value_2(
                        &raw const (*BitFieldStructType::cpp_scope((*type_).arrow())).base.base.base.base.base,
                    ) {
                        continue;
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        SetStringString::insert_move_string(headers, {
                            add_move_str(
                                t_2.p(),
                                {
                                    rt::ok!(SourceFileMap::path_from_v8_root_without_extension(
                                        t.p(),
                                        BitFieldStructType::get_position((*type_).arrow()).source
                                    ));
                                    t.live()
                                },
                                c".h".as_ptr(),
                            );
                            t_2.live()
                        });
                    }
                }
            }
            {
                let mut begin: TreeConstIteratorStringBasicString = SetStringString::begin(headers);
                let end: TreeConstIteratorStringBasicString = SetStringString::end(headers);
                while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin, end) {
                    let header: *const basic_string<i8> =
                        TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin);
                    print_str(
                        print_string(
                            print_str(
                                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"#include \"".as_ptr(),
                            ),
                            header,
                        ),
                        c"\"\n".as_ptr(),
                    );
                    TreeConstIteratorStringBasicString::inc(&raw mut begin);
                }
            }
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            rt::local!(cc_namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 2]);
                NamespaceScope::construct(
                    cc_namespaces,
                    (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
            }
            let _cc_namespaces = rt::guard(cc_namespaces);
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"class TorqueGeneratedBitFieldAsserts {\n".as_ptr(),
            );
            {
                let range: *const VectorBitFieldStructType = TypeOracle::get_bit_field_struct_types();
                for type_ in rt::each(
                    VectorBitFieldStructType::begin_const(range).__i,
                    VectorBitFieldStructType::end_const(range).__i,
                ) {
                    if !OptionalStorageBaseStringBasicString::has_value_2(
                        &raw const (*BitFieldStructType::cpp_scope((*type_).arrow())).base.base.base.base.base,
                    ) {
                        continue;
                    }
                    let scope: *const basic_string<i8> =
                        OptionalStringBasicString::deref(BitFieldStructType::cpp_scope((*type_).arrow()));
                    print_str(
                        print_source_position(
                            print_str(
                                print_string(
                                    print_str(
                                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"  // ".as_ptr(),
                                    ),
                                    BitFieldStructType::name((*type_).arrow()),
                                ),
                                c" (".as_ptr(),
                            ),
                            BitFieldStructType::get_position((*type_).arrow()),
                        ),
                        c")\n".as_ptr(),
                    );
                    let range_2: *const VectorBitField = BitFieldStructType::fields((*type_).arrow());
                    for field in
                        rt::each(VectorBitField::begin_const(range_2).__i, VectorBitField::end_const(range_2).__i)
                    {
                        let suffix: *const i8 = if (*field).num_bits == 1 { c"Bit".as_ptr() } else { c"Bits".as_ptr() };
                        let mut symbol = rt::room!(basic_string<i8>);
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            add_move_str(
                                &raw mut symbol,
                                {
                                    add_move_move(
                                        t_3.p(),
                                        {
                                            add_str_string(t.p(), scope, c"::".as_ptr());
                                            t.live()
                                        },
                                        {
                                            camelify_string(t_2.p(), &raw const (*field).name_and_type.name);
                                            t_2.live()
                                        },
                                    );
                                    t_3.live()
                                },
                                suffix,
                            );
                        }
                        let _symbol = rt::guard(&raw mut symbol);
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(
                                                basic_ostream::shl_i32(
                                                    print_str(
                                                        print_string(
                                                            print_str(
                                                                (cc_contents as *mut u8)
                                                                    .add(offset_of!(basic_stringstream, vptr_16))
                                                                    as *mut basic_ostream,
                                                                c"  static_assert(".as_ptr(),
                                                            ),
                                                            &raw const symbol,
                                                        ),
                                                        c"::kShift == ".as_ptr(),
                                                    ),
                                                    (*field).offset,
                                                ),
                                                c");\n".as_ptr(),
                                            ),
                                            c"  static_assert(".as_ptr(),
                                        ),
                                        &raw const symbol,
                                    ),
                                    c"::kSize == ".as_ptr(),
                                ),
                                (*field).num_bits,
                            ),
                            c");\n".as_ptr(),
                        );
                    }
                }
            }
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"};\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str_string(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        file_name,
                    );
                    t_2.live()
                },
                {
                    basic_stringstream::str(t_3.p(), cc_contents);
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
    pub hdr: *mut basic_ostream,
    pub inl: *mut basic_ostream,
    pub previous_field_end: basic_string<i8>,
    pub gen_name: basic_string<i8>,
    pub for_cpp_object_layout: bool,
}

impl ClassFieldOffsetGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CLASS_FIELD_OFFSET_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).gen_name);
        <basic_string<i8>>::destroy(&raw mut (*this).previous_field_end);
        FieldOffsetsGenerator::destroy(this as *mut FieldOffsetsGenerator);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        header: *mut basic_ostream,
        inline_header: *mut basic_ostream,
        type_: *const ClassType,
        gen_name: *mut basic_string<i8>,
        parent: *const ClassType,
        use_templates: bool,
        for_cpp_object_layout: bool,
    ) {
        *(this as *mut FieldOffsetsGenerator) = FieldOffsetsGenerator::new(type_);
        let _part = rt::part(this as *mut FieldOffsetsGenerator);
        (*this).base.vptr = &raw const CLASS_FIELD_OFFSET_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).hdr = header;
        (*this).inl = inline_header;
        rt::ok!(Self::first_field_start(&raw mut (*this).previous_field_end, type_, parent, use_templates));

        <basic_string<i8>>::construct_copy(&raw mut (*this).gen_name, gen_name);
        (*this).for_cpp_object_layout = for_cpp_object_layout;
    }

    #[inline]
    pub unsafe fn write_field(this: *mut Self, f: *const Field, size_string: *const basic_string<i8>) {
        print_str(print_source_position(print_str((*this).hdr, c"  // ".as_ptr()), (*f).pos), c"\n".as_ptr());
        let mut field = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                &raw mut field,
                {
                    add_str_move(t_2.p(), c"k".as_ptr(), {
                        camelify_string(t.p(), &raw const (*f).name_and_type.name);
                        t.live()
                    });
                    t_2.live()
                },
                c"Offset".as_ptr(),
            );
        }
        let _field = rt::guard(&raw mut field);
        let mut field_end = rt::room!(basic_string<i8>);
        add_str_string(&raw mut field_end, &raw const field, c"End".as_ptr());
        let _field_end = rt::guard(&raw mut field_end);
        print_str(
            print_string(
                print_str(
                    print_string(print_str((*this).hdr, c"  static constexpr int ".as_ptr()), &raw const field),
                    c" = ".as_ptr(),
                ),
                &raw const (*this).previous_field_end,
            ),
            c";\n".as_ptr(),
        );
        print_str(
            print_string(
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str((*this).hdr, c"  static constexpr int ".as_ptr()),
                                &raw const field_end,
                            ),
                            c" = ".as_ptr(),
                        ),
                        &raw const field,
                    ),
                    c" + ".as_ptr(),
                ),
                size_string,
            ),
            c" - 1;\n".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(&raw mut (*this).previous_field_end, {
                add_str_string(t.p(), &raw const field_end, c" + 1".as_ptr());
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn write_field_offset_getter(this: *mut Self, f: *const Field) {
        // A static constexpr int is more convenient than a getter if the offset is
        // known.
        // Only reached for fields with runtime-computed (conditional-slice)
        // offsets -- e.g. ScopeInfo's `module_variable_count?` or indexed
        // fields whose length is a flag-controlled Smi.
        //
        // For a cpp-layout class the getter Torque would emit here is a
        // method on `TorqueGeneratedFoo<D, P>`, which @cppObjectLayoutDefinition
        // strips. The hand-rolled C++ side provides its own Foo...Offset()
        // accessors (see e.g. module_variable_count_offset in scope-info.cc), so
        // we simply skip emission.
        if (*this).for_cpp_object_layout {
            return;
        }
        let mut function_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                &raw mut function_name,
                {
                    camelify_string(t.p(), &raw const (*f).name_and_type.name);
                    t.live()
                },
                c"Offset".as_ptr(),
            );
        }
        let _function_name = rt::guard(&raw mut function_name);
        rt::local!(params, VectorTemplateParameter);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, [TemplateParameter; 2]);
            VectorTemplateParameter::construct_from_initializer_list_initializer_list_5(
                params,
                initializer_list::<TemplateParameter> {
                    __begin: {
                        {
                            let a = t_2.p() as *mut TemplateParameter;
                            TemplateParameter::construct(a, {
                                <basic_string<i8>>::construct_with_s(t.p(), c"D".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });

                            TemplateParameter::construct(a.add(1), {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"P".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            });
                        }
                        t_2.live()
                    } as *const TemplateParameter,
                    __size: 2,
                },
            );
        }
        let _params = rt::guard(params);
        rt::local!(owner, Class);
        {
            rt::temp!(t, VectorTemplateParameter);
            rt::temp!(t_2, basic_string<i8>);
            Class::construct_with_template_parameters(
                owner,
                {
                    *t.p() = VectorTemplateParameter::new_move(params);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*this).gen_name);
                    t_2.live()
                },
            );
        }
        let _owner = rt::guard(owner);
        rt::local!(getter, Function);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Function::default_getter(
                getter,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"int".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                owner,
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const function_name);
                    t_2.live()
                },
            );
        }
        let _getter = rt::guard(getter);
        Function::print_declaration(getter, (*this).hdr, Function::AUTOMATIC_INDENTATION);
        {
            rt::temp!(t, function<*const __policy_storage, *mut basic_ostream>);
            rt::ok!(Function::print_definition(
                getter,
                (*this).inl,
                {
                    function::<*const __policy_storage, *mut basic_ostream>::construct::<WriteFieldOffsetGetterClosure>(
                        t.p(),
                        WriteFieldOffsetGetterClosure { this_: this, f },
                    );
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
    pub this_: *mut ClassFieldOffsetGenerator,
    pub f: *const Field,
}

impl WriteFieldOffsetGetterClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream) {
        // Item 1 in a flattened slice is the offset.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_str(stream, c"  return static_cast<int>(std::get<1>(".as_ptr()), {
                    Callable::prefix_name_for_cc_output(t_2.p(), {
                        ClassType::get_slice_macro_name(t.p(), (*(*this).this_).base.type_, (*this).f);
                        t.live()
                    });
                    t_2.live()
                }),
                c"(*static_cast<const D*>(this))));\n".as_ptr(),
            );
        }
    }
}

impl ClassFieldOffsetGenerator {
    #[inline]
    pub unsafe fn write_marker(this: *mut Self, marker: *const basic_string<i8>) {
        print_str(
            print_string(
                print_str(
                    print_string(print_str((*this).hdr, c"  static constexpr int ".as_ptr()), marker),
                    c" = ".as_ptr(),
                ),
                &raw const (*this).previous_field_end,
            ),
            c";\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn first_field_start(
        ret: *mut basic_string<i8>,
        type_: *const ClassType,
        parent: *const ClassType,
        use_templates: bool,
    ) {
        let mut parent_name = rt::room!(basic_string<i8>);
        if use_templates {
            <basic_string<i8>>::construct_with_s(&raw mut parent_name, c"P".as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::construct_copy(
                &raw mut parent_name,
                AggregateType::name(parent as *const AggregateType),
            );
        }
        let _parent_name = rt::guard(&raw mut parent_name);
        if ClassType::is_layout_defined_in_cpp(type_) {
            if !parent.is_null() {
                let mut packed_size: optional<usize> = ResidueClass::single_value(&rt::ok!(ClassType::size(parent)));
                if packed_size.to_bool() {
                    to_string_usize(ret, *optional::<usize>::deref_mut(&raw mut packed_size));
                    return;
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"sizeof(".as_ptr(), &raw const parent_name);
                        t.live()
                    },
                    c")".as_ptr(),
                );
            }
            return;
        }
        if !parent.is_null() && ClassType::is_shape(parent) {
            add_str_string(ret, &raw const parent_name, c"::kSize".as_ptr());
            return;
        }
        add_str_string(ret, &raw const parent_name, c"::kHeaderSize".as_ptr());
    }
}

pub static CLASS_FIELD_OFFSET_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque12_GLOBAL__N_125ClassFieldOffsetGeneratorE",
        FIELD_OFFSETS_GENERATOR_TYPE_INFO.p(),
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldOffsetGeneratorVtable {
    pub write_field: unsafe fn(*mut ClassFieldOffsetGenerator, *const Field, *const basic_string<i8>),
    pub write_field_offset_getter: unsafe fn(*mut ClassFieldOffsetGenerator, *const Field),
    pub write_marker: unsafe fn(*mut ClassFieldOffsetGenerator, *const basic_string<i8>),
    pub destroy: unsafe fn(*mut ClassFieldOffsetGenerator),
    pub delete: unsafe fn(*mut ClassFieldOffsetGenerator),
}

impl rt::Destroy for ClassFieldOffsetGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassFieldOffsetGenerator) { ClassFieldOffsetGenerator::destroy(this) }
}

pub static CLASS_FIELD_OFFSET_GENERATOR_VTABLE: rt::Const<(rt::VTable<ClassFieldOffsetGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CLASS_FIELD_OFFSET_GENERATOR_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ClassFieldOffsetGeneratorVtable {
            write_field: ClassFieldOffsetGenerator::write_field,
            write_field_offset_getter: ClassFieldOffsetGenerator::write_field_offset_getter,
            write_marker: ClassFieldOffsetGenerator::write_marker,
            destroy: ClassFieldOffsetGenerator::destroy,
            delete: |p0| unsafe {
                ClassFieldOffsetGenerator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl builtins_array_gen::Call<*mut basic_ostream, ()> for WriteFieldOffsetGetterClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream) { WriteFieldOffsetGetterClosure::call(this, stream) }
}

pub static WRITE_FIELD_OFFSET_GETTER_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque12_GLOBAL__N_125ClassFieldOffsetGenerator22WriteFieldOffsetGetterERKNS1_5FieldEEUlRNSt4__Cr13basic_ostreamIcNS7_11char_traitsIcEEEEE_"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppClassGenerator {
    pub type_: *const ClassType,
    pub name: basic_string<i8>,
    pub gen_name: basic_string<i8>,
    pub impl_: *mut basic_ostream,
}

impl CppClassGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).gen_name);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, type_: *const ClassType, impl_: *mut basic_ostream) {
        (*this).type_ = type_;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, AggregateType::name(type_ as *const AggregateType));

        add_str(&raw mut (*this).gen_name, c"TorqueGenerated".as_ptr(), &raw const (*this).name);
        (*this).impl_ = impl_;
    }
}

impl rt::Destroy for CppClassGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppClassGenerator) { CppClassGenerator::destroy(this) }
}

impl CppClassGenerator {
    pub unsafe fn generate_cpp_object_layout_definition_asserts(this: *mut Self) {
        print_str(
            print_string(
                print_str(
                    print_str(
                        print_source_position(
                            print_str((*this).impl_, c"// Definition ".as_ptr()),
                            Self::position(this),
                        ),
                        c"\n".as_ptr(),
                    ),
                    c"class ".as_ptr(),
                ),
                &raw const (*this).gen_name,
            ),
            c"Asserts {\n".as_ptr(),
        );
        rt::local!(g, ClassFieldOffsetGenerator);
        {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(ClassFieldOffsetGenerator::construct(
                g,
                (*this).impl_,
                (*this).impl_,
                (*this).type_,
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).gen_name);
                    t.live()
                },
                ClassType::get_super_class((*this).type_),
                /* use_templates= */ false,
                /* for_cpp_object_layout= */ true
            ));
        }
        let _g = rt::guard(g);
        let mut first_indexed_field_emitted = false;
        let range: *const VectorField = rt::ok!(AggregateType::fields((*this).type_ as *const AggregateType));
        for f in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
            rt::local!(scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
                scope,
                &raw const (*f).pos,
            );
            let _scope = rt::guard(scope);
            // For cpp-layout classes a single FLEXIBLE_ARRAY_MEMBER represents the
            // first variable-length tail. Subsequent variable-length fields share
            // that tail (with dynamic offsets), so don't attempt to generate their
            // constexpr offsets or verifier static_asserts.
            if OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*f).index.base.base.base.base.base)
                && !(*f).index_is_constant
            {
                if first_indexed_field_emitted {
                    continue;
                }
                first_indexed_field_emitted = true;
            }
            rt::ok!(FieldOffsetsGenerator::record_offset_for(g as *mut FieldOffsetsGenerator, f));
        }
        rt::ok!(FieldOffsetsGenerator::finish(g as *mut FieldOffsetsGenerator));
        print_str((*this).impl_, c"\n".as_ptr());
        first_indexed_field_emitted = false;
        let range_2: *const VectorField = rt::ok!(AggregateType::fields((*this).type_ as *const AggregateType));
        for f in rt::each(VectorField::begin_const(range_2).__i, VectorField::end_const(range_2).__i) {
            // Fields with conditional (runtime-computed) offsets have no Torque-
            // generated kFooOffset constant, so there's nothing to assert against
            // the C++ layout. They are asserted at runtime via DCHECKs in the
            // hand-rolled conditional-slice accessors.
            if !(*f).offset.base.base.base.base.base.has_value() {
                continue;
            }
            // Struct-typed fields are split into their component members in C++
            // (for example PositionInfo -> position_info_start,
            // position_info_end), so there's no single member to take offsetof
            // of.
            if TypeBase::is_struct_type((*f).name_and_type.type_ as *const TypeBase) {
                continue;
            }
            let is_indexed =
                OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*f).index.base.base.base.base.base)
                    && !(*f).index_is_constant;
            if is_indexed {
                if first_indexed_field_emitted {
                    continue;
                }
                first_indexed_field_emitted = true;
            }
            let mut field_offset = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    &raw mut field_offset,
                    {
                        add_str_move(t_2.p(), c"k".as_ptr(), {
                            camelify_string(t.p(), &raw const (*f).name_and_type.name);
                            t.live()
                        });
                        t_2.live()
                    },
                    c"Offset".as_ptr(),
                );
            }
            let _field_offset = rt::guard(&raw mut field_offset);
            let mut cpp_field_offset = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                if is_indexed {
                    add_move_str(
                        &raw mut cpp_field_offset,
                        {
                            add_str(t.p(), c"OFFSET_OF_DATA_START(".as_ptr(), &raw const (*this).name);
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                } else {
                    add_move_str(
                        &raw mut cpp_field_offset,
                        {
                            add_move(
                                t_4.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_str(t_2.p(), c"offsetof(".as_ptr(), &raw const (*this).name);
                                            t_2.live()
                                        },
                                        c", ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                &raw const (*f).name_and_type.name,
                            );
                            t_4.live()
                        },
                        c"_)".as_ptr(),
                    );
                }
            }
            let _cpp_field_offset = rt::guard(&raw mut cpp_field_offset);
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
                                                                print_str((*this).impl_, c"  static_assert(".as_ptr()),
                                                                &raw const field_offset,
                                                            ),
                                                            c" == ".as_ptr(),
                                                        ),
                                                        &raw const cpp_field_offset,
                                                    ),
                                                    c",\n".as_ptr(),
                                                ),
                                                c"                \"Value of ".as_ptr(),
                                            ),
                                            &raw const (*this).name,
                                        ),
                                        c"::".as_ptr(),
                                    ),
                                    &raw const field_offset,
                                ),
                                c" defined in Torque and offset of field ".as_ptr(),
                            ),
                            &raw const (*this).name,
                        ),
                        c"::".as_ptr(),
                    ),
                    &raw const (*f).name_and_type.name,
                ),
                c" in C++ do not match\");\n".as_ptr(),
            );
        }
        if !ClassType::is_abstract((*this).type_) && rt::ok!(ClassType::has_static_size((*this).type_)) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                print_string((*this).impl_, {
                    add_move_str(
                        t_6.p(),
                        {
                            add_move(
                                t_5.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_move(
                                                t_3.p(),
                                                {
                                                    add_move_str(
                                                        t_2.p(),
                                                        {
                                                            add_str(
                                                                t.p(),
                                                                c"  static_assert(kSize <= sizeof(".as_ptr(),
                                                                &raw const (*this).name,
                                                            );
                                                            t.live()
                                                        },
                                                        c") && sizeof(".as_ptr(),
                                                    );
                                                    t_2.live()
                                                },
                                                &raw const (*this).name,
                                            );
                                            t_3.live()
                                        },
                                        c") < kSize + alignof(".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                &raw const (*this).name,
                            );
                            t_5.live()
                        },
                        c"));\n".as_ptr(),
                    );
                    t_6.live()
                });
            }
        }
        print_str((*this).impl_, c"};\n\n".as_ptr());
    }

    pub unsafe fn position(this: *mut Self) -> SourcePosition { ClassType::get_position((*this).type_) }
}

impl ImplementationVisitor {
    pub unsafe fn generate_class_definitions(this: *mut Self, output_directory: *const basic_string<i8>) {
        rt::local!(forward_declarations, basic_stringstream);
        basic_stringstream::construct(forward_declarations);
        let _forward_declarations = rt::guard(forward_declarations);
        rt::local!(forward_declarations_filename, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            forward_declarations_filename,
            c"class-forward-declarations.h".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _forward_declarations_filename = rt::guard(forward_declarations_filename);
        {
            rt::local!(include_guard, utils::IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                utils::IncludeGuardScope::construct(
                    include_guard,
                    (forward_declarations as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), forward_declarations_filename);
                        t.live()
                    },
                );
            }
            let _include_guard = rt::guard(include_guard);
            rt::local!(forward_declarations_namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 2]);
                NamespaceScope::construct(
                    forward_declarations_namespaces,
                    (forward_declarations as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
            }
            let _forward_declarations_namespaces = rt::guard(forward_declarations_namespaces);
            // Emit forward declarations. Several class types can share a
            // generated name, and the order TypeOracle creates them in follows
            // type resolution, which is not stable across host platforms. Sort
            // and deduplicate so the file only depends on the set of classes.
            rt::local!(generated_names, SetStringString);
            SetStringString::construct(generated_names);
            let _generated_names = rt::guard(generated_names);
            {
                rt::local!(range, VectorClassType);
                TypeOracle::get_classes(range);
                let _range = rt::guard(range);
                for type_ in rt::values(VectorClassType::begin(range).__i, VectorClassType::end(range).__i) {
                    rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                        position_activator,
                        &mut ClassType::get_position(type_),
                    );
                    let _position_activator = rt::guard(position_activator);
                    {
                        rt::temp!(t, basic_string<i8>);
                        SetStringString::insert_move_string(generated_names, {
                            rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_ as *const Type));
                            t.live()
                        });
                    }
                }
            }
            {
                let mut begin: TreeConstIteratorStringBasicString = SetStringString::begin(generated_names);
                let end: TreeConstIteratorStringBasicString = SetStringString::end(generated_names);
                while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin, end) {
                    let name: *const basic_string<i8> =
                        TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin);
                    print_str(
                        print_string(
                            print_str(
                                (forward_declarations as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"class ".as_ptr(),
                            ),
                            name,
                        ),
                        c";\n".as_ptr(),
                    );
                    TreeConstIteratorStringBasicString::inc(&raw mut begin);
                }
            }
            {
                rt::local!(range, VectorClassType);
                TypeOracle::get_classes(range);
                let _range = rt::guard(range);
                for type_ in rt::values(VectorClassType::begin(range).__i, VectorClassType::end(range).__i) {
                    rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                        position_activator,
                        &mut ClassType::get_position(type_),
                    );
                    let _position_activator = rt::guard(position_activator);
                    let streams: *mut PerFileStreams =
                        GlobalContext::generated_per_file(ClassType::attributed_to_file(type_));
                    let implementation = (&raw mut (*streams).class_definition_ccfile as *mut u8)
                        .add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream;
                    if ClassType::should_generate_cpp_object_layout_definition_asserts(type_) {
                        rt::local!(g, CppClassGenerator);
                        CppClassGenerator::construct(g, type_, implementation);
                        let _g = rt::guard(g);
                        rt::ok!(CppClassGenerator::generate_cpp_object_layout_definition_asserts(g));
                    }
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        forward_declarations_filename,
                    );
                    t_2.live()
                },
                {
                    basic_stringstream::str(t_3.p(), forward_declarations);
                    t_3.live()
                },
            );
        }
    }

    pub unsafe fn generate_enum_verifiers(this: *mut Self, output_directory: *const basic_string<i8>) {
        rt::local!(file_name, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(file_name, c"enum-verifiers".as_ptr(), rt::zeroed!(allocator<i8>));
        let _file_name = rt::guard(file_name);
        rt::local!(cc_contents, basic_stringstream);
        basic_stringstream::construct(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        {
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include \"src/compiler/code-assembler.h\"\n".as_ptr(),
            );
            {
                let range: *const SetCppInclude = GlobalContext::cpp_includes();
                let mut begin: TreeConstIteratorCppInclude = SetCppInclude::begin_const(range);
                let end: TreeConstIteratorCppInclude = SetCppInclude::end_const(range);
                while ne_tree_const_iterator::<CppInclude, __tree_node<CppInclude, CppInclude>>(begin, end) {
                    let include: *const CppInclude = TreeConstIteratorCppInclude::deref::<CppInclude>(&raw const begin);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_str(
                                print_string(
                                    print_str(
                                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"#include ".as_ptr(),
                                    ),
                                    {
                                        string_literal_quote(t.p(), &raw const (*include).include_path);
                                        t.live()
                                    },
                                ),
                                c"\n".as_ptr(),
                            );
                        }
                    }
                    TreeConstIteratorCppInclude::inc(&raw mut begin);
                }
            }
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            rt::local!(cc_namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 3]);
                NamespaceScope::construct(
                    cc_namespaces,
                    (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    rt::EMPTY.as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 3,
                    },
                );
            }
            let _cc_namespaces = rt::guard(cc_namespaces);
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"class EnumVerifier {\n".as_ptr(),
            );
            {
                let range: *mut VectorEnumDescription = Ast::enum_descriptions(GlobalContext::ast());
                for desc in rt::each(VectorEnumDescription::begin(range).__i, VectorEnumDescription::end(range).__i) {
                    rt::local!(alias_checks, basic_stringstream);
                    basic_stringstream::construct(alias_checks);
                    let _alias_checks = rt::guard(alias_checks);
                    print_str(
                        print_source_position(
                            print_str(
                                print_string(
                                    print_str(
                                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"  // ".as_ptr(),
                                    ),
                                    &raw const (*desc).name,
                                ),
                                c" (".as_ptr(),
                            ),
                            (*desc).pos,
                        ),
                        c")\n".as_ptr(),
                    );
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"  void VerifyEnum_".as_ptr(),
                                    ),
                                    &raw const (*desc).name,
                                ),
                                c"(".as_ptr(),
                            ),
                            &raw const (*desc).constexpr_generates,
                        ),
                        c" x) {\n    switch(x) {\n".as_ptr(),
                    );
                    {
                        for entry in rt::each(
                            VectorEnumDescriptionEntry::begin_const(&raw const (*desc).entries).__i,
                            VectorEnumDescriptionEntry::end_const(&raw const (*desc).entries).__i,
                        ) {
                            if <basic_string<i8>>::empty(&raw const (*entry).alias_entry) {
                                print_str(
                                    print_string(
                                        print_str(
                                            (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"      case ".as_ptr(),
                                        ),
                                        &raw const (*entry).name,
                                    ),
                                    c": break;\n".as_ptr(),
                                );
                            } else {
                                // We don't add a case for this, because it aliases another entry, so
                                // we would have two cases for the same value.
                                print_str(
                                    print_string(
                                        print_str(
                                            print_string(
                                                print_str(
                                                    (alias_checks as *mut u8)
                                                        .add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
                                                    c"    static_assert(".as_ptr(),
                                                ),
                                                &raw const (*entry).name,
                                            ),
                                            c" == ".as_ptr(),
                                        ),
                                        &raw const (*entry).alias_entry,
                                    ),
                                    c");\n".as_ptr(),
                                );
                            }
                        }
                    }
                    if (*desc).is_open {
                        print_str(
                            (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"      default: break;\n".as_ptr(),
                        );
                    }
                    print_str(
                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"    }\n".as_ptr(),
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_string(
                            (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            {
                                basic_stringstream::str(t.p(), alias_checks);
                                t.live()
                            },
                        );
                    }
                    print_str(
                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"  }\n\n".as_ptr(),
                    );
                }
            }
            print_str(
                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"};\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), output_directory, c"/".as_ptr());
                                    t.live()
                                },
                                file_name,
                            );
                            t_2.live()
                        },
                        c".cc".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    basic_stringstream::str(t_4.p(), cc_contents);
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn generate_exported_macros_assembler(this: *mut Self, output_directory: *const basic_string<i8>) {
        rt::local!(file_name, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            file_name,
            c"exported-macros-assembler".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _file_name = rt::guard(file_name);
        rt::local!(h_contents, basic_stringstream);
        basic_stringstream::construct(h_contents);
        let _h_contents = rt::guard(h_contents);
        rt::local!(cc_contents, basic_stringstream);
        basic_stringstream::construct(cc_contents);
        let _cc_contents = rt::guard(cc_contents);
        rt::scoped!(VectorKytheInlineMetadata, h_rules = VectorKytheInlineMetadata::new());
        rt::scoped!(VectorKytheInlineMetadata, cc_rules = VectorKytheInlineMetadata::new());
        {
            rt::local!(include_guard, utils::IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                utils::IncludeGuardScope::construct(
                    include_guard,
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        add_str_string(t.p(), file_name, c".h".as_ptr());
                        t.live()
                    },
                );
            }
            let _include_guard = rt::guard(include_guard);
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include \"src/compiler/code-assembler.h\"\n".as_ptr(),
            );
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include \"src/execution/frames.h\"\n".as_ptr(),
            );
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include \"torque-generated/csa-types.h\"\n".as_ptr(),
            );
            {
                let range: *const SetCppInclude = GlobalContext::cpp_includes();
                let mut begin: TreeConstIteratorCppInclude = SetCppInclude::begin_const(range);
                let end: TreeConstIteratorCppInclude = SetCppInclude::end_const(range);
                while ne_tree_const_iterator::<CppInclude, __tree_node<CppInclude, CppInclude>>(begin, end) {
                    let include: *const CppInclude = TreeConstIteratorCppInclude::deref::<CppInclude>(&raw const begin);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_str(
                                print_string(
                                    print_str(
                                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"#include ".as_ptr(),
                                    ),
                                    {
                                        string_literal_quote(t.p(), &raw const (*include).include_path);
                                        t.live()
                                    },
                                ),
                                c"\n".as_ptr(),
                            );
                        }
                    }
                    TreeConstIteratorCppInclude::inc(&raw mut begin);
                }
            }
            print_str(
                print_string(
                    print_str(
                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"#include \"torque-generated/".as_ptr(),
                    ),
                    file_name,
                ),
                c".h\"\n".as_ptr(),
            );
            {
                rt::local!(range, VectorSourceId);
                SourceFileMap::all_sources(range);
                let _range = rt::guard(range);
                for file in rt::values(VectorSourceId::begin(range).__i, VectorSourceId::end(range).__i) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        print_string(
                            (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            {
                                add_move_str(
                                    t_3.p(),
                                    {
                                        add_str_move(t_2.p(), c"#include \"torque-generated/".as_ptr(), {
                                            rt::ok!(SourceFileMap::path_from_v8_root_without_extension(t.p(), file));
                                            t.live()
                                        });
                                        t_2.live()
                                    },
                                    c"-tq-csa.h\"\n".as_ptr(),
                                );
                                t_3.live()
                            },
                        );
                    }
                }
            }
            {
                rt::local!(h_namespaces, NamespaceScope);
                {
                    rt::temp!(t, [basic_string<i8>; 2]);
                    NamespaceScope::construct(
                        h_namespaces,
                        (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"internal".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                }
                let _h_namespaces = rt::guard(h_namespaces);
                rt::local!(cc_namespaces, NamespaceScope);
                {
                    rt::temp!(t, [basic_string<i8>; 2]);
                    NamespaceScope::construct(
                        cc_namespaces,
                        (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"internal".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                }
                let _cc_namespaces = rt::guard(cc_namespaces);
                print_str(print_str(print_str(print_str(print_str((h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"class V8_EXPORT_PRIVATE TorqueGeneratedExportedMacrosAssembler {\n".as_ptr()), c" public:\n".as_ptr()), c"  explicit TorqueGeneratedExportedMacrosAssembler(compiler::CodeAssemblerState* state) : state_(state) {\n".as_ptr()), c"    USE(state_);\n".as_ptr()), c"  }\n".as_ptr());
                {
                    let range: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
                    for declarable in rt::each(
                        VectorDeclarableUniquePtrAllocator::begin_const(range).__i,
                        VectorDeclarableUniquePtrAllocator::end_const(range).__i,
                    ) {
                        let mut macro_: *mut TorqueMacro = TorqueMacro::dynamic_cast((*declarable).get());
                        if !(!macro_.is_null() && TorqueMacro::is_exported_to_csa(macro_)) {
                            continue;
                        }
                        rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                            position_activator,
                            &mut Declarable::position(macro_ as *const Declarable),
                        );
                        let _position_activator = rt::guard(position_activator);
                        rt::local!(assembler, Class);
                        {
                            rt::temp!(t, basic_string<i8>);
                            Class::construct(assembler, {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"TorqueGeneratedExportedMacrosAssembler".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            });
                        }
                        let _assembler = rt::guard(assembler);
                        rt::scoped!(VectorStringAllocator, generated_parameter_names = VectorStringAllocator::new());
                        rt::local!(f, Function);
                        rt::ok!(Self::generate_function(
                            f,
                            this,
                            assembler,
                            Callable::readable_name(macro_ as *const Callable),
                            Callable::signature(macro_ as *const Callable),
                            Callable::parameter_names(macro_ as *const Callable),
                            false,
                            &raw mut generated_parameter_names
                        ));
                        let _f = rt::guard(f);
                        let ident_pos: SourcePosition = Declarable::identifier_position(macro_ as *const Declarable);
                        if GlobalContext::has_kythe_inline_metadata() && ident_pos.source.is_valid() {
                            rt::local!(vname_sig, basic_string<i8>);
                            <basic_string<i8>>::construct_copy(
                                vname_sig,
                                Callable::external_name(macro_ as *const Callable),
                            );
                            let _vname_sig = rt::guard(vname_sig);
                            rt::local!(vname_path, basic_string<i8>);
                            kythe_source_file_path(vname_path, ident_pos.source);
                            let _vname_path = rt::guard(vname_path);
                            {
                                rt::temp!(t, ImplementationVisitorGenerateExportedMacrosAssemblerClosure);
                                rt::temp!(t_2, function_7<*mut basic_ostream, usize>);
                                Function::set_kythe_callback(f, {
                                    <function_7<*mut basic_ostream, usize>>::construct_2::<
                                        ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
                                    >(t_2.p(), {
                                        {
                                            let v = t.p();
                                            (*v).h_contents = h_contents;
                                            (*v).cc_contents = cc_contents;
                                            (*v).h_rules = &raw mut h_rules;
                                            (*v).cc_rules = &raw mut cc_rules;
                                            <basic_string<i8>>::construct_move(&raw mut (*v).vname_sig, vname_sig);

                                            <basic_string<i8>>::construct_move(&raw mut (*v).vname_path, vname_path);
                                        }
                                        t.live()
                                    });
                                    t_2.live()
                                });
                            }
                        }
                        Function::print_declaration(
                            f,
                            (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            Function::AUTOMATIC_INDENTATION,
                        );
                        {
                            rt::temp!(t, function<*const __policy_storage, *mut basic_ostream>);
                            rt::ok!(Function::print_definition(
                                f,
                                (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                {
                                    function::<*const __policy_storage, *mut basic_ostream>::construct::<
                                        ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2,
                                    >(
                                        t.p(),
                                        ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2 {
                                            macro_: &raw mut macro_,
                                            generated_parameter_names: &raw mut generated_parameter_names,
                                        },
                                    );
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
                            (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c" private:\n".as_ptr(),
                        ),
                        c"  compiler::CodeAssemblerState* state_;\n".as_ptr(),
                    ),
                    c"};\n".as_ptr(),
                );
            }
            emit_kythe_inline_metadata(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                &raw const h_rules,
            );
        }
        emit_kythe_inline_metadata(
            (cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            &raw const cc_rules,
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), output_directory, c"/".as_ptr());
                                    t.live()
                                },
                                file_name,
                            );
                            t_2.live()
                        },
                        c".h".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    basic_stringstream::str(t_4.p(), h_contents);
                    t_4.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), output_directory, c"/".as_ptr());
                                    t.live()
                                },
                                file_name,
                            );
                            t_2.live()
                        },
                        c".cc".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    basic_stringstream::str(t_4.p(), cc_contents);
                    t_4.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    pub h_contents: *mut basic_stringstream,
    pub cc_contents: *mut basic_stringstream,
    pub h_rules: *mut VectorKytheInlineMetadata,
    pub cc_rules: *mut VectorKytheInlineMetadata,
    pub vname_sig: basic_string<i8>,
    pub vname_path: basic_string<i8>,
}

impl ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).h_contents = (*p1).h_contents;
        (*this).cc_contents = (*p1).cc_contents;
        (*this).h_rules = (*p1).h_rules;
        (*this).cc_rules = (*p1).cc_rules;
        <basic_string<i8>>::construct_copy(&raw mut (*this).vname_sig, &raw const (*p1).vname_sig);

        <basic_string<i8>>::construct_copy(&raw mut (*this).vname_path, &raw const (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).h_contents = (*p1).h_contents;
        (*this).cc_contents = (*p1).cc_contents;
        (*this).h_rules = (*p1).h_rules;
        (*this).cc_rules = (*p1).cc_rules;
        <basic_string<i8>>::construct_move(&raw mut (*this).vname_sig, &raw mut (*p1).vname_sig);
        <basic_string<i8>>::construct_move(&raw mut (*this).vname_path, &raw mut (*p1).vname_path);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream, begin: usize, end: usize) {
        if stream == ((*this).h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, KytheInlineMetadata);
                VectorKytheInlineMetadata::push_back_move_move_10((*this).h_rules, {
                    KytheInlineMetadata::generates(
                        t_3.p(),
                        begin,
                        end,
                        {
                            <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).vname_sig);
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*this).vname_path);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
        } else if stream
            == ((*this).cc_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, KytheInlineMetadata);
                VectorKytheInlineMetadata::push_back_move_move_10((*this).cc_rules, {
                    KytheInlineMetadata::generates(
                        t_3.p(),
                        begin,
                        end,
                        {
                            <basic_string<i8>>::construct_copy(t.p(), &raw const (*this).vname_sig);
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_copy(t_2.p(), &raw const (*this).vname_path);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).vname_path);
        <basic_string<i8>>::destroy(&raw mut (*this).vname_sig);
    }
}

impl rt::Destroy for ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure) {
        ImplementationVisitorGenerateExportedMacrosAssemblerClosure::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2 {
    pub macro_: *mut *mut TorqueMacro,
    pub generated_parameter_names: *mut VectorStringAllocator,
}

impl ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream) {
        print_str(
            print_string(
                print_str(stream, c"return ".as_ptr()),
                Callable::external_name(*(*this).macro_ as *const Callable),
            ),
            c"(state_".as_ptr(),
        );
        for name in rt::each(
            VectorStringAllocator::begin((*this).generated_parameter_names).__i,
            VectorStringAllocator::end((*this).generated_parameter_names).__i,
        ) {
            print_string(print_str(stream, c", ".as_ptr()), name);
        }
        print_str(stream, c");".as_ptr());
    }
}

impl ConstructCopy for ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ImplementationVisitorGenerateExportedMacrosAssemblerClosure::construct_copy(this, p1)
    }
}

impl builtins_collections_gen::Call<*mut basic_ostream, usize, usize>
    for ImplementationVisitorGenerateExportedMacrosAssemblerClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream, begin: usize, end: usize) {
        ImplementationVisitorGenerateExportedMacrosAssemblerClosure::call(this, stream, begin, end)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ImplementationVisitorGenerateExportedMacrosAssemblerClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ImplementationVisitorGenerateExportedMacrosAssemblerClosure::destroy(this) }
}

pub static IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque21ImplementationVisitor31GenerateExportedMacrosAssemblerERKNSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEE3$_1"));

impl builtins_array_gen::Call<*mut basic_ostream, ()>
    for ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream) {
        ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2::call(this, stream)
    }
}

pub static IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"ZN2v88internal6torque21ImplementationVisitor31GenerateExportedMacrosAssemblerERKNSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEE3$_0"));

pub unsafe fn collect_all_fields(
    path: *const basic_string<i8>,
    field: *const Field,
    result: *mut VectorStringAllocator,
) {
    if Type::struct_supertype((*field).name_and_type.type_).to_bool() {
        let mut next_path = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                &raw mut next_path,
                {
                    add(t.p(), path, &raw const (*field).name_and_type.name);
                    t.live()
                },
                c".".as_ptr(),
            );
        }
        let _next_path = rt::guard(&raw mut next_path);
        let struct_type: *const StructType =
            StructType::dynamic_cast_2((*field).name_and_type.type_ as *const TypeBase);
        let range: *const VectorField = rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
        for inner_field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
            rt::ok!(collect_all_fields(&raw const next_path, inner_field, result));
        }
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(result, {
                add(t.p(), path, &raw const (*field).name_and_type.name);
                t.live()
            });
        }
    }
}

impl ImplementationVisitor {
    pub unsafe fn generate_csa_types(this: *mut Self, output_directory: *const basic_string<i8>) {
        rt::local!(file_name, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(file_name, c"csa-types".as_ptr(), rt::zeroed!(allocator<i8>));
        let _file_name = rt::guard(file_name);
        rt::local!(h_contents, basic_stringstream);
        basic_stringstream::construct(h_contents);
        let _h_contents = rt::guard(h_contents);
        {
            rt::local!(include_guard, utils::IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                utils::IncludeGuardScope::construct(
                    include_guard,
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        add_str_string(t.p(), file_name, c".h".as_ptr());
                        t.live()
                    },
                );
            }
            let _include_guard = rt::guard(include_guard);
            print_str(
                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#include \"src/compiler/code-assembler.h\"\n\n".as_ptr(),
            );
            rt::local!(h_namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 2]);
                NamespaceScope::construct(
                    h_namespaces,
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
            }
            let _h_namespaces = rt::guard(h_namespaces);
            // Generates headers for all structs in a topologically-sorted order, since
            // TypeOracle keeps them in the order of their resolution
            let range: *const VectorAggregateTypeUniquePtrAllocator = TypeOracle::get_aggregate_types();
            for type_ in rt::each(
                VectorAggregateTypeUniquePtrAllocator::begin_const(range).__i,
                VectorAggregateTypeUniquePtrAllocator::end_const(range).__i,
            ) {
                let struct_type = StructType::dynamic_cast((*type_).get() as *mut TypeBase) as *const StructType;
                if struct_type.is_null() {
                    continue;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"struct ".as_ptr(),
                            ),
                            {
                                StructType::get_generated_type_name_impl(t.p(), struct_type);
                                t.live()
                            },
                        ),
                        c" {\n".as_ptr(),
                    );
                }
                {
                    let range_2: *const VectorField =
                        rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
                    for field in rt::each(VectorField::begin_const(range_2).__i, VectorField::end_const(range_2).__i) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_string(
                                print_str(
                                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"  ".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::get_generated_type_name(t.p(), (*field).name_and_type.type_));
                                    t.live()
                                },
                            );
                        }
                        print_str(
                            print_string(
                                print_str(
                                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c" ".as_ptr(),
                                ),
                                &raw const (*field).name_and_type.name,
                            ),
                            c";\n".as_ptr(),
                        );
                    }
                }
                print_str(
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\n  std::tuple<".as_ptr(),
                );
                let mut first = true;
                {
                    rt::local!(range_2, VectorTypePtrAllocator);
                    rt::ok!(lower_type(range_2, struct_type as *const Type));
                    let _range = rt::guard(range_2);
                    for lowered_type in
                        rt::values(VectorTypePtrAllocator::begin(range_2).__i, VectorTypePtrAllocator::end(range_2).__i)
                    {
                        if !first {
                            print_str(
                                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c", ".as_ptr(),
                            );
                        }
                        first = false;
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_string(
                                (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                {
                                    rt::ok!(Type::get_generated_type_name(t.p(), lowered_type));
                                    t.live()
                                },
                            );
                        }
                    }
                }
                rt::scoped!(VectorStringAllocator, all_fields = VectorStringAllocator::new());
                {
                    let range_2: *const VectorField =
                        rt::ok!(AggregateType::fields(struct_type as *const AggregateType));
                    for field in rt::each(VectorField::begin_const(range_2).__i, VectorField::end_const(range_2).__i) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::ok!(collect_all_fields(
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        rt::EMPTY.as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                field,
                                &raw mut all_fields
                            ));
                        }
                    }
                }
                print_str(
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"> Flatten() const {\n    return std::make_tuple(".as_ptr(),
                );
                print_comma_separated_list_string(
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    &raw const all_fields,
                );
                print_str(
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c");\n".as_ptr(),
                );
                print_str(
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"  }\n".as_ptr(),
                );
                print_str(
                    (h_contents as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"};\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(t.p(), output_directory, c"/".as_ptr());
                                    t.live()
                                },
                                file_name,
                            );
                            t_2.live()
                        },
                        c".h".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    basic_stringstream::str(t_4.p(), h_contents);
                    t_4.live()
                },
            );
        }
    }
}

pub unsafe fn report_all_unused_macros() {
    let range: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
    for declarable in rt::each(
        VectorDeclarableUniquePtrAllocator::begin_const(range).__i,
        VectorDeclarableUniquePtrAllocator::end_const(range).__i,
    ) {
        if !Declarable::is_macro((*declarable).arrow()) || Declarable::is_extern_macro((*declarable).arrow()) {
            continue;
        }
        let macro_: *mut Macro = Macro::cast((*declarable).get());
        if Macro::is_used(macro_) {
            continue;
        }
        if Declarable::is_torque_macro(macro_ as *const Declarable)
            && TorqueMacro::is_exported_to_csa(TorqueMacro::cast(macro_ as *mut Declarable))
        {
            continue;
        }
        // TODO(gsps): Mark methods of generic structs used if they are used in any
        // instantiation
        let method: *mut Method = Method::dynamic_cast(macro_ as *mut Declarable);
        if !method.is_null() {
            let struct_type: *mut StructType =
                StructType::dynamic_cast(Method::aggregate_type(method) as *mut TypeBase);
            if !struct_type.is_null() {
                if OptionalStorageBaseGenericTypeSpecializationKey::has_value_2(
                    &raw const (*Type::get_specialized_from(struct_type as *const Type)).base.base.base.base.base,
                ) {
                    continue;
                }
            }
        }
        rt::local!(ignored_prefixes, VectorStringAllocator);
        {
            rt::temp!(t, [basic_string<i8>; 3]);
            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                ignored_prefixes,
                initializer_list::<basic_string<i8>> {
                    __begin: {
                        {
                            let a = t.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(a, c"Convert<".as_ptr(), rt::zeroed!(allocator<i8>));

                            <basic_string<i8>>::construct_with_s(
                                a.add(1),
                                c"Cast<".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );

                            <basic_string<i8>>::construct_with_s(
                                a.add(2),
                                c"FromConstexpr<".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t.live()
                    } as *const basic_string<i8>,
                    __size: 3,
                },
            );
        }
        let _ignored_prefixes = rt::guard(ignored_prefixes);
        rt::local!(name, basic_string<i8>);
        <basic_string<i8>>::construct_copy(name, Callable::readable_name(macro_ as *const Callable));
        let _name = rt::guard(name);
        let ignore = starts_with_single_underscore(name)
            || any_of_3::<__wrap_iter<*mut basic_string<i8>>, ReportAllUnusedMacrosClosure, *mut basic_string<i8>>(
                VectorStringAllocator::begin(ignored_prefixes),
                VectorStringAllocator::end(ignored_prefixes),
                ReportAllUnusedMacrosClosure { name: name },
            );
        if !ignore {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        lint_3::<8, *const basic_string<i8>, *const [i8; 17]>(
                            t.p(),
                            rt::literal(b"Macro '\0"),
                            Callable::readable_name(macro_ as *const Callable),
                            rt::literal(b"' is never used.\0"),
                        );
                        t.live()
                    },
                    Declarable::identifier_position(macro_ as *const Declarable),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportAllUnusedMacrosClosure {
    pub name: *const basic_string<i8>,
}

impl ReportAllUnusedMacrosClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, prefix: *const basic_string<i8>) -> bool {
        string_starts_with((*this).name, prefix)
    }
}

impl builder::Call<basic_string<i8>> for ReportAllUnusedMacrosClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, prefix: *const basic_string<i8>) -> bool {
        ReportAllUnusedMacrosClosure::call(this, prefix)
    }
}
