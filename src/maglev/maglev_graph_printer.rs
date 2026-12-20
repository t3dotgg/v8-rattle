// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-printer.cc, src/maglev/maglev-graph-printer.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream, ostream_vtable,
};
use crate::imports::cout;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__ios::fpos::streampos;
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_ostream;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893};
use crate::lib::__vector::vector::__Cr_vector_BasicBlock_ptr_65289;
use crate::lib::fstream::ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{op_shl_char_traits_i8, op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{ios, ios_base, ios_base_seekdir, ios_vtable};
use crate::lib::set::{set_3e82, set_BasicBlock_ptr, set_PropertyKey_060a, set_ValueNode_ptr_02b1, set_usize};
use crate::lib::streambuf::{streambuf, streambuf_vtable};
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBase_Iterator_};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::register_base::{op_shl_Register_const_i8_ptr, op_shl_XMMRegister_const_i8_ptr};
use crate::src::codegen::source_position::op_ne;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::compiler::backend::instruction::{InstructionOperand, op_shl_InstructionOperand_ref};
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::__algorithm::replace::replace_ba9c;
use crate::src::copies::lib::__math::logarithms::log10_i32_0;
use crate::src::diagnostics::gdb_jit::GetMaglevGraphFilename;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{
    GetCurrentGraphLabeller, MaglevGraphLabeller, MaglevGraphLabeller_Provenance, PrintNode, PrintNodeLabel,
    op_shl_PrintNodeLabel_ref,
};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    CompactInterpreterFrameState, LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
    MergePointRegisterState,
};
use crate::src::maglev::maglev_ir::{
    BasicBlockRef, BigIntBinaryOperation, BranchControlNode, BuiltinContinuationDeoptFrame, Call, CallBuiltin,
    CallForwardVarargs, CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf,
    CallWithArrayLike, CallWithSpread, CheckDerivedConstructResult, ConstInput, Construct, ConstructForwardVarargs,
    ConstructInvokeStubDeoptFrame, ConstructWithSpread, ControlNode, CreateArrayLiteral, CreateFunctionContext,
    CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral, CreateShallowObjectLiteral,
    DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, DeoptFrame, DeoptInfo, ExceptionHandlerInfo,
    FastCreateClosure, Field, Float64ToString, ForInNext, FunctionEntryStackCheck, GenericAdd, GenericBitwiseAnd,
    GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual,
    GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan,
    GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight,
    GenericShiftRightLogical, GenericStrictEqual, GenericSubtract, GetIterator, GetKeyedGeneric, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, InlinedAllocation, InlinedArgumentsDeoptFrame, Int32ToString,
    InterpretedDeoptFrame, JumpLoop, LazyDeoptInfo, LoadDictionaryField, LoadGlobal, LoadNamedFromSuperGeneric,
    LoadNamedGeneric, Node, NodeBase, NumberToString, ObjectIsArray, Phi, ReduceInterruptBudgetForLoop,
    SetKeyedGeneric, SetNamedGeneric, SmiToString, StoreContextSlotWithWriteBarrier, StoreGlobal,
    StoreInArrayLiteralGeneric, StringConcat, StringEqual, StringLocaleCompareIntl, Switch, TestInstanceOf, Throw,
    ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperNotCalledIfTdzHole, ToName, ToNumberOrNumeric, ToObject, ToString, UnconditionalControlNode, ValueNode,
    VirtualObject, VirtualObjectList_Iterator_, deopt_frame_frame_type, field_type, maglev_IsDead_T_12105_365db,
    opcode, value_representation, virtual_object_for_each_slot_iteration_mode,
};
use crate::src::maglev::maglev_phase::{MaglevPhase, kAnyUseMarking};
use crate::src::maglev::maglev_regalloc_data::{LoadMergeState_ValueNode_ptr_ptr, RegisterMerge};
use crate::src::maglev::maglev_regalloc_node_info::{InputLocation, RegallocValueNodeInfo, ValueLocation, kInvalidNodeId};
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::objects::op_shl_Tagged_Object;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::utils::utils::op_shl_BytecodeOffset;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

pub unsafe fn IntWidth(val: i32) -> i32 {
    if val == -1 {
        return 2;
    }
    rt::f64_to_i32(rt::math::ceil(log10_i32_0(val.wrapping_add(1))))
}

pub unsafe fn MaxIdWidth(max_node_id: u32, padding_adjustement: i32) -> i32 {
    let mut max_width = IntWidth(MaglevGraphLabeller::max_node_id(GetCurrentGraphLabeller()));
    if max_node_id != kInvalidNodeId {
        max_width = max_width.wrapping_add(IntWidth(max_node_id as i32).wrapping_add(1));
    }
    max_width.wrapping_add(2).wrapping_add(padding_adjustement)
}

pub unsafe fn PrintPaddedId(
    os: *mut ostream,
    max_node_id: u32,
    has_regalloc_data: bool,
    node: *mut NodeBase,
    padding: *mut basic_string<i8>,
    padding_adjustement: i32,
) {
    let id = MaglevGraphLabeller::NodeId(GetCurrentGraphLabeller(), node);
    let id_width = IntWidth(id);
    let other_id_width: i32 = if has_regalloc_data && NodeBase::has_id(node) {
        1i32.wrapping_add(IntWidth(NodeBase::id(node) as i32))
    } else {
        0
    };
    let max_width = MaxIdWidth(max_node_id, padding_adjustement);
    let padding_width = max_width.wrapping_sub(id_width).wrapping_sub(other_id_width).max(0);
    for _ in 0..padding_width {
        op_shl_i8_char_traits_i8_allocator_i8(os, padding);
    }
    if (*v8_flags.p()).log_colour.to_bool() {
        op_shl_char_traits_i8_i8_ptr(os, c"\x1b[0m".as_ptr());
    }
    if has_regalloc_data && NodeBase::has_id(node) {
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32(os, NodeBase::id(node)), c"/".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(os, MaglevGraphLabeller::NodeId(GetCurrentGraphLabeller(), node)),
        c": ".as_ptr(),
    );
}

pub unsafe fn PrintPadding(os: *mut ostream, size: i32) {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8(op_shl_char_traits_i8(os, setfill_i8(b' ' as i8)), setw(size)),
        rt::EMPTY.as_ptr(),
    );
}

pub unsafe fn PrintPadding_u32(os: *mut ostream, max_node_id: u32, padding_adjustement: i32) {
    PrintPadding(os, MaxIdWidth(max_node_id, padding_adjustement));
}

pub type ConnectionLocation = u32;
pub const kTop: ConnectionLocation = 1 << 0;
pub const kLeft: ConnectionLocation = 1 << 1;
pub const kRight: ConnectionLocation = 1 << 2;
pub const kBottom: ConnectionLocation = 1 << 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Connection {
    pub connected: u8,
}

impl Connection {
    #[inline]
    pub unsafe fn new() -> Self { Self { connected: 0 } }

    #[inline]
    pub unsafe fn Connect(this: *mut Self, loc: ConnectionLocation) { (*this).connected |= loc as u8; }

    #[inline]
    pub unsafe fn AddHorizontal(this: *mut Self) {
        Self::Connect(this, kLeft);
        Self::Connect(this, kRight);
    }

    #[inline]
    pub unsafe fn AddVertical(this: *mut Self) {
        Self::Connect(this, kTop);
        Self::Connect(this, kBottom);
    }

    #[inline]
    pub unsafe fn ToString(self) -> *const i8 {
        match self.connected as ConnectionLocation {
            0 => return c" ".as_ptr(),
            kTop => return c"╵".as_ptr(),
            kLeft => return c"╴".as_ptr(),
            kRight => return c"╶".as_ptr(),
            kBottom => return c"╷".as_ptr(),
            3 => return c"╯".as_ptr(),
            5 => return c"╰".as_ptr(),
            10 => return c"╮".as_ptr(),
            12 => return c"╭".as_ptr(),
            9 => return c"│".as_ptr(),
            6 => return c"─".as_ptr(),
            11 => return c"┤".as_ptr(),
            13 => return c"├".as_ptr(),
            7 => return c"┴".as_ptr(),
            14 => return c"┬".as_ptr(),
            15 => return c"┼".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn op_shl(os: *mut ostream, c: Connection) -> *mut ostream { op_shl_char_traits_i8_i8_ptr(os, c.ToString()) }

/// Print the vertical parts of connection arrows, optionally connecting arrows
/// that were only first created on this line (passed in "arrows_starting_here")
/// and should therefore connect rightwards instead of upwards.
pub unsafe fn PrintVerticalArrows(
    os: *mut ostream,
    targets: *const __Cr_vector_BasicBlock_ptr_65289,
    arrows_starting_here: *mut set_usize,
    targets_starting_here: *mut set_BasicBlock_ptr,
    is_loop: bool,
) {
    let mut saw_start = false;
    let mut line_color: i32 = -1;
    let mut current_color: i32 = -1;
    let mut i: usize = 0;
    while i < __Cr_vector_BasicBlock_ptr_65289::size(targets) {
        let mut desired_color = line_color;
        let mut c = Connection::new();
        if saw_start {
            Connection::AddHorizontal(&raw mut c);
        }
        if __Cr_op_ne_T_T_76893::<usize, __Cr___tree_node_c55ed<usize, usize>>(
            set_usize::find_usize_ref(arrows_starting_here, &raw const i),
            set_usize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<usize, usize>>(arrows_starting_here),
        ) || __Cr_op_ne_T_T_76893::<*mut BasicBlock, __Cr___tree_node_c55ed<*mut BasicBlock, *mut BasicBlock>>(
            set_BasicBlock_ptr::__Cr_find_T_1d1a9(
                targets_starting_here,
                __Cr_vector_BasicBlock_ptr_65289::op_index_const(targets, i),
            ),
            set_BasicBlock_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut BasicBlock, *mut BasicBlock>>(
                targets_starting_here,
            ),
        ) {
            desired_color = (i % 6 + 1) as i32;
            line_color = desired_color;
            Connection::Connect(&raw mut c, kRight);
            Connection::Connect(&raw mut c, if is_loop { kTop } else { kBottom });
            saw_start = true;
        }
        // Only add the vertical connection if there was no other connection.
        if c.connected == 0 && !(*__Cr_vector_BasicBlock_ptr_65289::op_index_const(targets, i)).is_null() {
            desired_color = (i % 6 + 1) as i32;
            Connection::AddVertical(&raw mut c);
        }
        if (*v8_flags.p()).log_colour.to_bool() && desired_color != current_color && desired_color != -1 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\x1b[0;3".as_ptr()), desired_color),
                c"m".as_ptr(),
            );
            current_color = desired_color;
        }
        op_shl(os, c);
        i = i.wrapping_add(1);
    }
    // If there are no arrows starting here, clear the color. Otherwise,
    // PrintPaddedId will clear it.
    if (*v8_flags.p()).log_colour.to_bool()
        && set_usize::__Cr_empty_const_bcfa1(arrows_starting_here)
        && set_BasicBlock_ptr::__Cr_empty_const_bcfa1(targets_starting_here)
    {
        op_shl_char_traits_i8_i8_ptr(os, c"\x1b[0m".as_ptr());
    }
}

/// Add a target to the target list in the first non-null position from the end.
/// This might have to extend the target list if there is no free spot.
pub unsafe fn AddTarget(targets: *mut __Cr_vector_BasicBlock_ptr_65289, target: *mut BasicBlock) -> usize {
    if __Cr_vector_BasicBlock_ptr_65289::size(targets) == 0
        || !(*__Cr_vector_BasicBlock_ptr_65289::back(targets)).is_null()
    {
        __Cr_vector_BasicBlock_ptr_65289::__Cr_push_back_T_7444b(targets, target);
        return __Cr_vector_BasicBlock_ptr_65289::size(targets).wrapping_sub(1);
    }
    let mut i = __Cr_vector_BasicBlock_ptr_65289::size(targets);
    while i > 0 {
        if !(*__Cr_vector_BasicBlock_ptr_65289::op_index(targets, i - 1)).is_null() {
            break;
        }
        i -= 1;
    }
    *__Cr_vector_BasicBlock_ptr_65289::op_index(targets, i) = target;
    i
}

/// If the target is not a fallthrough, add i to the target list in the first
/// non-null position from the end. This might have to extend the target list if
/// there is no free spot. Returns true if it was added, false if it was a
/// fallthrough.
pub unsafe fn AddTargetIfNotNext(
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    target: *mut BasicBlock,
    next_block: *mut BasicBlock,
    arrows_starting_here: *mut set_usize,
) -> bool {
    if next_block == target {
        return false;
    }
    let index = AddTarget(targets, target);
    if !arrows_starting_here.is_null() {
        set_usize::__Cr_insert_usize_ref_aaf95(arrows_starting_here, &raw const index);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitorOstream_vtable {
    pub destroy: unsafe extern "C" fn(*mut MaglevPrintingVisitorOstream),
    pub delete: unsafe extern "C" fn(*mut MaglevPrintingVisitorOstream),
    pub overflow: unsafe fn(*mut MaglevPrintingVisitorOstream, i32) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitorOstream {
    pub vptr: *const rt::Table,
    pub base_streambuf: streambuf,
    pub os_: *mut ostream,
    pub targets_: *mut __Cr_vector_BasicBlock_ptr_65289,
    pub padding_size_: i32,
    pub previous_was_new_line_: bool,
    pub base_ios: ios,
}

unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_0(p0: *mut MaglevPrintingVisitorOstream) {
    MaglevPrintingVisitorOstream::dtor(p0)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_1(p0: *mut MaglevPrintingVisitorOstream) {
    MaglevPrintingVisitorOstream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_2(p0: *mut streambuf) {
    MaglevPrintingVisitorOstream::dtor((p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_streambuf))
        as *mut MaglevPrintingVisitorOstream)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_3(p0: *mut streambuf) {
    MaglevPrintingVisitorOstream::dtor((p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_streambuf))
        as *mut MaglevPrintingVisitorOstream);
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_streambuf)) as *mut rt::c_void
    );
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_4(p0: *mut streambuf, p1: *const locale) {
    streambuf::imbue(p0, p1)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_5(
    p0: *mut streambuf,
    p1: *mut i8,
    p2: isize,
) -> *mut streambuf {
    streambuf::setbuf(p0, p1, p2)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_6(
    p0: *mut streambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    streambuf::seekoff(p0, p1, p2, p3)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_7(p0: *mut streambuf, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0, p1, p2)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_8(p0: *mut streambuf) -> i32 { streambuf::sync(p0) }
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_9(p0: *mut streambuf) -> isize { streambuf::showmanyc(p0) }
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_10(p0: *mut streambuf, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0, p1, p2)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_11(p0: *mut streambuf) -> i32 { streambuf::underflow(p0) }
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_12(p0: *mut streambuf) -> i32 { streambuf::uflow(p0) }
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_13(p0: *mut streambuf, p1: i32) -> i32 {
    streambuf::pbackfail(p0, p1)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_14(p0: *mut streambuf, p1: *const i8, p2: isize) -> isize {
    streambuf::xsputn(p0, p1, p2)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_15(p0: *mut streambuf, p1: i32) -> i32 {
    MaglevPrintingVisitorOstream::overflow(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_streambuf))
            as *mut MaglevPrintingVisitorOstream,
        p1,
    )
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_16(p0: *mut ios) {
    MaglevPrintingVisitorOstream::dtor(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_ios)) as *mut MaglevPrintingVisitorOstream
    )
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTABLE_17(p0: *mut ios) {
    MaglevPrintingVisitorOstream::dtor(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_ios)) as *mut MaglevPrintingVisitorOstream
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_ios)) as *mut rt::c_void);
}
pub static MaglevPrintingVisitorOstream_VTABLE: rt::Const<(
    rt::VTableOf<MaglevPrintingVisitorOstream_vtable, 1>,
    rt::VTable<streambuf_vtable>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(MaglevPrintingVisitorOstream, base_ios) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevPrintingVisitorOstream_vtable {
            destroy: MaglevPrintingVisitorOstream_VTABLE_0,
            delete: MaglevPrintingVisitorOstream_VTABLE_1,
            overflow: MaglevPrintingVisitorOstream::overflow,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MaglevPrintingVisitorOstream, base_streambuf) as isize),
        type_info: std::ptr::null(),
        slots: streambuf_vtable {
            destroy: MaglevPrintingVisitorOstream_VTABLE_2,
            delete: MaglevPrintingVisitorOstream_VTABLE_3,
            imbue: MaglevPrintingVisitorOstream_VTABLE_4,
            setbuf: MaglevPrintingVisitorOstream_VTABLE_5,
            seekoff: MaglevPrintingVisitorOstream_VTABLE_6,
            seekpos: MaglevPrintingVisitorOstream_VTABLE_7,
            sync: MaglevPrintingVisitorOstream_VTABLE_8,
            showmanyc: MaglevPrintingVisitorOstream_VTABLE_9,
            xsgetn: MaglevPrintingVisitorOstream_VTABLE_10,
            underflow: MaglevPrintingVisitorOstream_VTABLE_11,
            uflow: MaglevPrintingVisitorOstream_VTABLE_12,
            pbackfail: MaglevPrintingVisitorOstream_VTABLE_13,
            xsputn: MaglevPrintingVisitorOstream_VTABLE_14,
            overflow: MaglevPrintingVisitorOstream_VTABLE_15,
        },
    },
    rt::VTableOf {
        offsets: [-(offset_of!(MaglevPrintingVisitorOstream, base_ios) as isize)],
        offset_to_top: -(offset_of!(MaglevPrintingVisitorOstream, base_ios) as isize),
        type_info: std::ptr::null(),
        slots: ios_vtable {
            destroy: MaglevPrintingVisitorOstream_VTABLE_16,
            delete: MaglevPrintingVisitorOstream_VTABLE_17,
        },
    },
));

unsafe extern "C" fn MaglevPrintingVisitorOstream_VTT_0(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTT_1(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTT_2(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(96) as *mut ostream)
}
unsafe extern "C" fn MaglevPrintingVisitorOstream_VTT_3(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(96) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(96) as *mut rt::c_void);
}
static MaglevPrintingVisitorOstream_VTT_TABLES: rt::Const<(
    rt::VTableOf<ostream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [96],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostream_vtable {
            destroy: MaglevPrintingVisitorOstream_VTT_0,
            delete: MaglevPrintingVisitorOstream_VTT_1,
        },
    },
    rt::VTableOf {
        offsets: [-96],
        offset_to_top: -96,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: MaglevPrintingVisitorOstream_VTT_2, delete: MaglevPrintingVisitorOstream_VTT_3 },
    },
));
pub static MaglevPrintingVisitorOstream_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const MaglevPrintingVisitorOstream_VTABLE.0.0.slots as *const rt::Table,
    &raw const MaglevPrintingVisitorOstream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const MaglevPrintingVisitorOstream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const MaglevPrintingVisitorOstream_VTABLE.0.2.slots as *const rt::Table,
]);

impl MaglevPrintingVisitorOstream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, targets: *mut __Cr_vector_BasicBlock_ptr_65289) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base_ios)) as *mut ios);
        Self::ctor_base(this, MaglevPrintingVisitorOstream_VTT.p() as *const *const rt::Table, os, targets);
    }

    #[inline]
    pub unsafe fn ctor_base(
        this: *mut Self,
        vtt: *const *const rt::Table,
        os: *mut ostream,
        targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_streambuf.vptr = &raw const MaglevPrintingVisitorOstream_VTABLE.0.1.slots as *const rt::Table;
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).base_streambuf);
        streambuf::ctor(&raw mut (*this).base_streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_streambuf.vptr = &raw const MaglevPrintingVisitorOstream_VTABLE.0.1.slots as *const rt::Table;
        (*this).os_ = os;
        (*this).targets_ = targets;
        (*this).padding_size_ = 0;
        (*this).previous_was_new_line_ = true;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, MaglevPrintingVisitorOstream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base_ios)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        streambuf::dtor(&raw mut (*this).base_streambuf);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn cast(os: unique_ptr_ostream) -> *mut Self { os.get() as *mut Self }

    #[inline]
    pub unsafe fn set_padding(this: *mut Self, padding_size: i32) { (*this).padding_size_ = padding_size; }

    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 {
        if c == -1 {
            return c;
        }
        if (*this).previous_was_new_line_ {
            {
                rt::temp!(t_1, set_usize);
                rt::temp!(t_2, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*this).os_,
                    (*this).targets_,
                    {
                        set_usize::ctor(t_1.p());
                        t_1.live()
                    },
                    {
                        set_BasicBlock_ptr::ctor(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            PrintPadding((*this).os_, (*this).padding_size_);
        }
        streambuf::sputc(ios::rdbuf(rt::virtual_base_const::<ostream, ios>((*this).os_, -3)), c as i8);
        (*this).previous_was_new_line_ = c == b'\n' as i32;
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineCountingStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut LineCountingStream),
    pub delete: unsafe extern "C" fn(*mut LineCountingStream),
    pub overflow: unsafe fn(*mut LineCountingStream, i32) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineCountingStream {
    pub vptr: *const rt::Table,
    pub base_streambuf: streambuf,
    pub os_: *mut ostream,
    pub current_line_: i32,
    pub base_ios: ios,
}

impl rt::Destroy for LineCountingStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut LineCountingStream) { LineCountingStream::dtor(this) }
}

unsafe extern "C" fn LineCountingStream_VTABLE_0(p0: *mut LineCountingStream) { LineCountingStream::dtor(p0) }
unsafe extern "C" fn LineCountingStream_VTABLE_1(p0: *mut LineCountingStream) {
    LineCountingStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn LineCountingStream_VTABLE_2(p0: *mut streambuf) {
    LineCountingStream::dtor(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_streambuf)) as *mut LineCountingStream
    )
}
unsafe extern "C" fn LineCountingStream_VTABLE_3(p0: *mut streambuf) {
    LineCountingStream::dtor(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_streambuf)) as *mut LineCountingStream
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(LineCountingStream, base_streambuf)) as *mut rt::c_void);
}
unsafe extern "C" fn LineCountingStream_VTABLE_4(p0: *mut streambuf, p1: *const locale) { streambuf::imbue(p0, p1) }
unsafe extern "C" fn LineCountingStream_VTABLE_5(p0: *mut streambuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    streambuf::setbuf(p0, p1, p2)
}
unsafe extern "C" fn LineCountingStream_VTABLE_6(
    p0: *mut streambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    streambuf::seekoff(p0, p1, p2, p3)
}
unsafe extern "C" fn LineCountingStream_VTABLE_7(p0: *mut streambuf, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0, p1, p2)
}
unsafe extern "C" fn LineCountingStream_VTABLE_8(p0: *mut streambuf) -> i32 { streambuf::sync(p0) }
unsafe extern "C" fn LineCountingStream_VTABLE_9(p0: *mut streambuf) -> isize { streambuf::showmanyc(p0) }
unsafe extern "C" fn LineCountingStream_VTABLE_10(p0: *mut streambuf, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0, p1, p2)
}
unsafe extern "C" fn LineCountingStream_VTABLE_11(p0: *mut streambuf) -> i32 { streambuf::underflow(p0) }
unsafe extern "C" fn LineCountingStream_VTABLE_12(p0: *mut streambuf) -> i32 { streambuf::uflow(p0) }
unsafe extern "C" fn LineCountingStream_VTABLE_13(p0: *mut streambuf, p1: i32) -> i32 { streambuf::pbackfail(p0, p1) }
unsafe extern "C" fn LineCountingStream_VTABLE_14(p0: *mut streambuf, p1: *const i8, p2: isize) -> isize {
    streambuf::xsputn(p0, p1, p2)
}
unsafe extern "C" fn LineCountingStream_VTABLE_15(p0: *mut streambuf, p1: i32) -> i32 {
    LineCountingStream::overflow(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_streambuf)) as *mut LineCountingStream,
        p1,
    )
}
unsafe extern "C" fn LineCountingStream_VTABLE_16(p0: *mut ios) {
    LineCountingStream::dtor((p0 as *mut u8).sub(offset_of!(LineCountingStream, base_ios)) as *mut LineCountingStream)
}
unsafe extern "C" fn LineCountingStream_VTABLE_17(p0: *mut ios) {
    LineCountingStream::dtor((p0 as *mut u8).sub(offset_of!(LineCountingStream, base_ios)) as *mut LineCountingStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(LineCountingStream, base_ios)) as *mut rt::c_void);
}
pub static LineCountingStream_VTABLE: rt::Const<(
    rt::VTableOf<LineCountingStream_vtable, 1>,
    rt::VTable<streambuf_vtable>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(LineCountingStream, base_ios) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LineCountingStream_vtable {
            destroy: LineCountingStream_VTABLE_0,
            delete: LineCountingStream_VTABLE_1,
            overflow: LineCountingStream::overflow,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LineCountingStream, base_streambuf) as isize),
        type_info: std::ptr::null(),
        slots: streambuf_vtable {
            destroy: LineCountingStream_VTABLE_2,
            delete: LineCountingStream_VTABLE_3,
            imbue: LineCountingStream_VTABLE_4,
            setbuf: LineCountingStream_VTABLE_5,
            seekoff: LineCountingStream_VTABLE_6,
            seekpos: LineCountingStream_VTABLE_7,
            sync: LineCountingStream_VTABLE_8,
            showmanyc: LineCountingStream_VTABLE_9,
            xsgetn: LineCountingStream_VTABLE_10,
            underflow: LineCountingStream_VTABLE_11,
            uflow: LineCountingStream_VTABLE_12,
            pbackfail: LineCountingStream_VTABLE_13,
            xsputn: LineCountingStream_VTABLE_14,
            overflow: LineCountingStream_VTABLE_15,
        },
    },
    rt::VTableOf {
        offsets: [-(offset_of!(LineCountingStream, base_ios) as isize)],
        offset_to_top: -(offset_of!(LineCountingStream, base_ios) as isize),
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: LineCountingStream_VTABLE_16, delete: LineCountingStream_VTABLE_17 },
    },
));

unsafe extern "C" fn LineCountingStream_VTT_0(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn LineCountingStream_VTT_1(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn LineCountingStream_VTT_2(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(88) as *mut ostream) }
unsafe extern "C" fn LineCountingStream_VTT_3(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(88) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
static LineCountingStream_VTT_TABLES: rt::Const<(rt::VTableOf<ostream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [88],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: ostream_vtable { destroy: LineCountingStream_VTT_0, delete: LineCountingStream_VTT_1 },
        },
        rt::VTableOf {
            offsets: [-88],
            offset_to_top: -88,
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: LineCountingStream_VTT_2, delete: LineCountingStream_VTT_3 },
        },
    ));
pub static LineCountingStream_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const LineCountingStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const LineCountingStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const LineCountingStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const LineCountingStream_VTABLE.0.2.slots as *const rt::Table,
]);

impl LineCountingStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, LineCountingStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base_ios)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        streambuf::dtor(&raw mut (*this).base_streambuf);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base_ios)) as *mut ios);
        Self::ctor_base(this, LineCountingStream_VTT.p() as *const *const rt::Table, os);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table, os: *mut ostream) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_streambuf.vptr = &raw const LineCountingStream_VTABLE.0.1.slots as *const rt::Table;
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).base_streambuf);
        streambuf::ctor(&raw mut (*this).base_streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_streambuf.vptr = &raw const LineCountingStream_VTABLE.0.1.slots as *const rt::Table;
        (*this).os_ = os;
        (*this).current_line_ = 1;
    }

    #[inline]
    pub unsafe fn current_line(this: *const Self) -> i32 { (*this).current_line_ }

    #[inline]
    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 {
        if c == -1 {
            return c;
        }
        if c == b'\n' as i32 {
            (*this).current_line_ = (*this).current_line_.wrapping_add(1);
        }
        streambuf::sputc(ios::rdbuf(rt::virtual_base_const::<ostream, ios>((*this).os_, -3)), c as i8);
        c
    }
}

impl MaglevPrintingVisitor {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, graph: *mut Graph, phase: MaglevPhase) {
        (*this).os_ = os;
        (*this).counting_stream_ = os as *mut LineCountingStream;
        let p_1 = rt::operator_new(size_of::<MaglevPrintingVisitorOstream>()) as *mut MaglevPrintingVisitorOstream;
        MaglevPrintingVisitorOstream::ctor(p_1, (*this).os_, &raw mut (*this).targets_);
        (*this).os_for_additional_info_ = unique_ptr_ostream::new_165(p_1 as *mut ostream);
        set_BasicBlock_ptr::ctor(&raw mut (*this).loop_headers_);
        (*this).targets_ = __Cr_vector_BasicBlock_ptr_65289::new();
        (*this).max_node_id_ = kInvalidNodeId;
        (*this).existing_provenance_ = MaglevGraphLabeller_Provenance::new();
        (*this).phase_ = phase;
        (*this).is_maglev_ = !MaglevCompilationInfo::is_turbolev(Graph::compilation_info(graph));
    }

    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"Graph\n\n".as_ptr());
        for block in rt::values(Graph::begin(graph), Graph::end(graph)) {
            if NodeBase::Is::<{ NodeBase::opcode_of_JumpLoop }>(BasicBlock::control_node(block) as *const NodeBase) {
                set_BasicBlock_ptr::__Cr_insert_T_c100b(
                    &raw mut (*this).loop_headers_,
                    &mut UnconditionalControlNode::target(NodeBase::Cast::<JumpLoop>(
                        BasicBlock::control_node(block) as *mut NodeBase
                    ) as *const UnconditionalControlNode),
                );
            }
            if (*this).max_node_id_ == kInvalidNodeId {
                if Self::has_regalloc_data(this) && NodeBase::has_id(BasicBlock::control_node(block) as *const NodeBase)
                {
                    (*this).max_node_id_ = NodeBase::id(BasicBlock::control_node(block) as *const NodeBase);
                }
            } else {
                (*this).max_node_id_ =
                    (*this).max_node_id_.max(NodeBase::id(BasicBlock::control_node(block) as *const NodeBase));
            }
        }
        // Precalculate the maximum number of targets.
        let mut block_it = Graph::begin(graph);
        while block_it != Graph::end(graph) {
            let block = *block_it;
            replace_ba9c(
                __Cr_vector_BasicBlock_ptr_65289::begin(&raw mut (*this).targets_),
                __Cr_vector_BasicBlock_ptr_65289::end(&raw mut (*this).targets_),
                &raw const block,
                &std::ptr::null_mut::<BasicBlock>(),
            );
            if __Cr_op_ne_T_T_76893::<*mut BasicBlock, __Cr___tree_node_c55ed<*mut BasicBlock, *mut BasicBlock>>(
                set_BasicBlock_ptr::__Cr_find_T_1d1a9(&raw mut (*this).loop_headers_, &raw const block),
                set_BasicBlock_ptr::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*mut BasicBlock, *mut BasicBlock>>(
                    &raw mut (*this).loop_headers_,
                ),
            ) {
                AddTarget(&raw mut (*this).targets_, block);
            }
            let node = BasicBlock::control_node(block);
            if NodeBase::Is::<{ NodeBase::opcode_of_JumpLoop }>(node as *const NodeBase) {
                let target = UnconditionalControlNode::target(
                    NodeBase::Cast::<JumpLoop>(node as *mut NodeBase) as *const UnconditionalControlNode
                );
                replace_ba9c(
                    __Cr_vector_BasicBlock_ptr_65289::begin(&raw mut (*this).targets_),
                    __Cr_vector_BasicBlock_ptr_65289::end(&raw mut (*this).targets_),
                    &raw const target,
                    &std::ptr::null_mut::<BasicBlock>(),
                );
            } else if NodeBase::Is_UnconditionalControlNode(node as *const NodeBase) {
                AddTargetIfNotNext(
                    &raw mut (*this).targets_,
                    UnconditionalControlNode::target(NodeBase::Cast::<UnconditionalControlNode>(node as *mut NodeBase)),
                    *block_it.add(1),
                    std::ptr::null_mut::<set_usize>(),
                );
            } else if NodeBase::Is_BranchControlNode(node as *const NodeBase) {
                AddTargetIfNotNext(
                    &raw mut (*this).targets_,
                    BranchControlNode::if_true(NodeBase::Cast::<BranchControlNode>(node as *mut NodeBase)),
                    *block_it.add(1),
                    std::ptr::null_mut::<set_usize>(),
                );
                AddTargetIfNotNext(
                    &raw mut (*this).targets_,
                    BranchControlNode::if_false(NodeBase::Cast::<BranchControlNode>(node as *mut NodeBase)),
                    *block_it.add(1),
                    std::ptr::null_mut::<set_usize>(),
                );
            } else if NodeBase::Is::<{ NodeBase::opcode_of_Switch }>(node as *const NodeBase) {
                let mut i: i32 = 0;
                while i < Switch::size(NodeBase::Cast::<Switch>(node as *mut NodeBase)) {
                    let target = Switch::targets(NodeBase::Cast::<Switch>(node as *mut NodeBase)).offset(i as isize)
                        as *const BasicBlockRef;
                    AddTargetIfNotNext(
                        &raw mut (*this).targets_,
                        BasicBlockRef::block_ptr(target),
                        *block_it.add(1),
                        std::ptr::null_mut::<set_usize>(),
                    );
                    i += 1;
                }
                if Switch::has_fallthrough(NodeBase::Cast::<Switch>(node as *mut NodeBase)) {
                    let fallthrough_target = Switch::fallthrough(NodeBase::Cast::<Switch>(node as *mut NodeBase));
                    AddTargetIfNotNext(
                        &raw mut (*this).targets_,
                        fallthrough_target,
                        *block_it.add(1),
                        std::ptr::null_mut::<set_usize>(),
                    );
                }
            }
            block_it = block_it.add(1);
        }
    }

    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let mut loop_position: usize = usize::MAX;
        if set_BasicBlock_ptr::__Cr_erase_T_10817(&raw mut (*this).loop_headers_, &raw const block) > 0 {
            loop_position = AddTarget(&raw mut (*this).targets_, block);
        }
        let mut saw_start = false;
        let mut current_color: i32 = -1;
        let mut line_color: i32 = -1;
        let mut i: usize = 0;
        while i < __Cr_vector_BasicBlock_ptr_65289::size(&raw const (*this).targets_) {
            let mut desired_color = line_color;
            let mut c = Connection::new();
            if saw_start {
                Connection::AddHorizontal(&raw mut c);
            }
            // If this is one of the arrows pointing to this block, terminate the
            // line by connecting it rightwards.
            if *__Cr_vector_BasicBlock_ptr_65289::op_index(&raw mut (*this).targets_, i) == block {
                // Update the color of the line.
                desired_color = (i % 6 + 1) as i32;
                line_color = desired_color;
                Connection::Connect(&raw mut c, kRight);
                // If this is the loop header, go down instead of up and don't clear
                // the target.
                if i == loop_position {
                    Connection::Connect(&raw mut c, kBottom);
                } else {
                    Connection::Connect(&raw mut c, kTop);
                    *__Cr_vector_BasicBlock_ptr_65289::op_index(&raw mut (*this).targets_, i) =
                        std::ptr::null_mut::<BasicBlock>();
                }
                saw_start = true;
            } else if c.connected == 0
                && !(*__Cr_vector_BasicBlock_ptr_65289::op_index(&raw mut (*this).targets_, i)).is_null()
            {
                // If this is another arrow, connect it, but only if that doesn't
                // clobber any existing drawing. Set the current color, but don't update
                // the overall color.
                desired_color = (i % 6 + 1) as i32;
                Connection::AddVertical(&raw mut c);
            }
            if (*v8_flags.p()).log_colour.to_bool() && current_color != desired_color && desired_color != -1 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"\x1b[0;3".as_ptr()), desired_color),
                    c"m".as_ptr(),
                );
                current_color = desired_color;
            }
            op_shl((*this).os_, c);
            i += 1;
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, if saw_start { c"►".as_ptr() } else { c" ".as_ptr() });
        if (*v8_flags.p()).log_colour.to_bool() {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"\x1b[0m".as_ptr());
        }
        ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr((*this).os_, c"Block b".as_ptr()), BasicBlock::id(block));
        if BasicBlock::has_state(block) && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block))
        {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c" (resumable)".as_ptr());
        }
        if BasicBlock::is_exception_handler_block(block) {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c" (exception handler)".as_ptr());
        }
        if BasicBlock::is_loop(block) && BasicBlock::has_state(block) {
            if MergePointInterpreterFrameState::is_loop_with_peeled_iteration(BasicBlock::state(block)) {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c" peeled".as_ptr());
            }
            let loop_effects = LoopMergePointInterpreterFrameState::loop_effects(
                MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(block)),
            );
            if !loop_effects.is_null() {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c" (effects:".as_ptr());
                if (*loop_effects).unstable_aspects_cleared {
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c" ua".as_ptr());
                }
                if (*loop_effects).elements_kind_transitioned {
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c" et".as_ptr());
                }
                if set_3e82::__Cr_size_const_bb77d(&raw const (*loop_effects).context_slot_written.base) != 0 {
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c" c".as_ptr()),
                        set_3e82::__Cr_size_const_bb77d(&raw const (*loop_effects).context_slot_written.base),
                    );
                }
                if set_ValueNode_ptr_02b1::__Cr_size_const_bb77d(&raw const (*loop_effects).objects_written.base) != 0 {
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c" o".as_ptr()),
                        set_ValueNode_ptr_02b1::__Cr_size_const_bb77d(&raw const (*loop_effects).objects_written.base),
                    );
                }
                if set_PropertyKey_060a::__Cr_size_const_bb77d(&raw const (*loop_effects).keys_cleared.base) != 0 {
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c" k".as_ptr()),
                        set_PropertyKey_060a::__Cr_size_const_bb77d(&raw const (*loop_effects).keys_cleared.base),
                    );
                }
                op_shl_char_traits_i8_i8_ptr((*this).os_, c")".as_ptr());
            }
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info_),
            1,
        );
        block_process_result::kContinue
    }
}

pub unsafe fn PrintInputLocationAndAdvance(
    os: *mut ostream,
    node: *mut ValueNode,
    input_location: *mut *mut InputLocation,
) {
    let allocation =
        NodeBase::TryCast::<InlinedAllocation, { NodeBase::opcode_of_InlinedAllocation }>(&raw mut (*node).base.base);
    if !allocation.is_null() {
        if InlinedAllocation::HasBeenAnalysed(allocation) && InlinedAllocation::HasBeenElided(allocation) {
            op_shl_char_traits_i8_i8_ptr(os, c"(elided)".as_ptr());
            return;
        }
    }
    if !(*input_location).is_null() {
        op_shl_InstructionOperand_ref(os, ValueLocation::operand(*input_location as *mut ValueLocation));
        *input_location = (*input_location).add(1);
    }
}

pub unsafe fn PrintSingleDeoptFrame(
    os: *mut ostream,
    frame: *const DeoptFrame,
    current_input_location: *mut *mut InputLocation,
    mut lazy_deopt_info_if_top_frame: *mut LazyDeoptInfo,
) {
    match DeoptFrame::type_(frame) {
        deopt_frame_frame_type::kInterpretedFrame => {
            op_shl_BytecodeOffset(
                op_shl_char_traits_i8_i8_ptr(os, c"@".as_ptr()),
                InterpretedDeoptFrame::bytecode_position(DeoptFrame::as_interpreted_const(frame)),
            );
            if !(*v8_flags.p()).print_maglev_deopt_verbose.to_bool() {
                let mut count: i32 = 0;
                CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_48282(InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_const(frame)), InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_const(frame)), &mut PrintSingleDeoptFrame_Lambda_460 { count: &raw mut count });
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()), count),
                    c" live vars)".as_ptr(),
                );
                return;
            }
            op_shl_char_traits_i8_i8_ptr(os, c" : {".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(os, c"<closure>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted_const(frame)))
                            .base
                            .base,
                    ),
                ),
                c":".as_ptr(),
            );
            PrintInputLocationAndAdvance(
                os,
                InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted_const(frame)),
                current_input_location,
            );
            CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_const_189_3b7bf(InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted_const(frame)), InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_const(frame)), &mut PrintSingleDeoptFrame_Lambda_471 { os, lazy_deopt_info_if_top_frame: &raw mut lazy_deopt_info_if_top_frame, current_input_location });
            op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
        }
        deopt_frame_frame_type::kConstructInvokeStubFrame => {
            op_shl_char_traits_i8_i8_ptr(os, c"@ConstructInvokeStub".as_ptr());
            if !(*v8_flags.p()).print_maglev_deopt_verbose.to_bool() {
                return;
            }
            op_shl_char_traits_i8_i8_ptr(os, c" : {".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(os, c"<this>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*ConstructInvokeStubDeoptFrame::receiver_const(
                            DeoptFrame::as_construct_stub_const(frame),
                        ))
                        .base
                        .base,
                    ),
                ),
                c":".as_ptr(),
            );
            PrintInputLocationAndAdvance(
                os,
                ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub_const(frame)),
                current_input_location,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(os, c", <context>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*ConstructInvokeStubDeoptFrame::context_const(
                            DeoptFrame::as_construct_stub_const(frame),
                        ))
                        .base
                        .base,
                    ),
                ),
                c":".as_ptr(),
            );
            PrintInputLocationAndAdvance(
                os,
                ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub_const(frame)),
                current_input_location,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
        }
        deopt_frame_frame_type::kInlinedArgumentsFrame => {
            op_shl_BytecodeOffset(
                op_shl_char_traits_i8_i8_ptr(os, c"@".as_ptr()),
                InlinedArgumentsDeoptFrame::bytecode_position(DeoptFrame::as_inlined_arguments_const(frame)),
            );
            if !(*v8_flags.p()).print_maglev_deopt_verbose.to_bool() {
                return;
            }
            op_shl_char_traits_i8_i8_ptr(os, c" : {".as_ptr());
            let arguments = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_const(frame));
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(os, c"<this>:".as_ptr()),
                    &PrintNodeLabel::new(&raw const (**arguments.op_index(0)).base.base),
                ),
                c":".as_ptr(),
            );
            PrintInputLocationAndAdvance(os, *arguments.op_index(0), current_input_location);
            if arguments.size() > 1 {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            for i in 1..arguments.size() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"a".as_ptr()), i - 1),
                            c":".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (**arguments.op_index(i)).base.base),
                    ),
                    c":".as_ptr(),
                );
                PrintInputLocationAndAdvance(os, *arguments.op_index(i), current_input_location);
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
        }
        deopt_frame_frame_type::kBuiltinContinuationFrame => {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"@".as_ptr()),
                Builtins::name(*BuiltinContinuationDeoptFrame::builtin_id(DeoptFrame::as_builtin_continuation_const(
                    frame,
                ))),
            );
            if !(*v8_flags.p()).print_maglev_deopt_verbose.to_bool() {
                return;
            }
            op_shl_char_traits_i8_i8_ptr(os, c" : {".as_ptr());
            let mut arg_index: i32 = 0;
            let range_1 = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation_const(frame));
            for node in rt::values(range_1.begin(), range_1.end()) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"a".as_ptr()), arg_index),
                            c":".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c":".as_ptr(),
                );
                PrintInputLocationAndAdvance(os, node, current_input_location);
                arg_index = arg_index.wrapping_add(1);
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(os, c"<context>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*BuiltinContinuationDeoptFrame::context_const(
                            DeoptFrame::as_builtin_continuation_const(frame),
                        ))
                        .base
                        .base,
                    ),
                ),
                c":".as_ptr(),
            );
            PrintInputLocationAndAdvance(
                os,
                BuiltinContinuationDeoptFrame::context_const(DeoptFrame::as_builtin_continuation_const(frame)),
                current_input_location,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
        }
        _ => {}
    }
    if (*v8_flags.p()).print_maglev_deopt_verbose.to_bool() {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(op_shl_char_traits_i8_i8_ptr(os, c" (addr:".as_ptr()), frame as *const rt::c_void),
            c")".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintSingleDeoptFrame_Lambda_460 {
    pub count: *mut i32,
}

impl PrintSingleDeoptFrame_Lambda_460 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        *(*this).count = (*(*this).count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintSingleDeoptFrame_Lambda_471 {
    pub os: *mut ostream,
    pub lazy_deopt_info_if_top_frame: *mut *mut LazyDeoptInfo,
    pub current_input_location: *mut *mut InputLocation,
}

impl PrintSingleDeoptFrame_Lambda_471 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr((*this).os, c", ".as_ptr()), {
                    Register::ToString(t_1.p(), &raw const reg);
                    t_1.live()
                }),
                c":".as_ptr(),
            );
        }
        if !(*(*this).lazy_deopt_info_if_top_frame).is_null()
            && LazyDeoptInfo::IsResultRegister(*(*this).lazy_deopt_info_if_top_frame, reg)
        {
            op_shl_char_traits_i8_i8_ptr((*this).os, c"<result>".as_ptr());
            if !(*(*this).current_input_location).is_null() {
                *(*this).current_input_location = (*(*this).current_input_location).add(1);
            }
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref((*this).os, &PrintNodeLabel::new(&raw const (*node).base.base)),
                c":".as_ptr(),
            );
            PrintInputLocationAndAdvance((*this).os, node, (*this).current_input_location);
        }
    }
}

pub unsafe fn PrintVirtualObject(os: *mut ostream, vobj: *mut VirtualObject) {
    op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr());
    let mut is_first = true;
    VirtualObject::maglev_ForEachSlot_Lambda_Lambda_ref_ForEachSlotIterationMode_5899_69469(
        vobj,
        &mut PrintVirtualObject_Lambda { is_first: &raw mut is_first, os },
        virtual_object_for_each_slot_iteration_mode::kDefault,
    );
    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintVirtualObject_Lambda {
    pub is_first: *mut bool,
    pub os: *mut ostream,
}

impl PrintVirtualObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value_node: *mut ValueNode, desc: Field) -> bool {
        match desc.type_ {
            field_type::kTagged | field_type::kTrustedPointer | field_type::kInt32 | field_type::kFloat64 => {
                if !*(*this).is_first {
                    op_shl_char_traits_i8_i8_ptr((*this).os, c",".as_ptr());
                }
                *(*this).is_first = false;
                op_shl_PrintNodeLabel_ref((*this).os, &PrintNodeLabel::new(&raw const (*value_node).base.base));
                let nested = NodeBase::TryCast::<VirtualObject, { NodeBase::opcode_of_VirtualObject }>(
                    &raw mut (*value_node).base.base,
                );
                if !nested.is_null() {
                    op_shl_char_traits_i8_i8_ptr((*this).os, c"=VO".as_ptr());
                    PrintVirtualObject((*this).os, nested);
                }
            }
            field_type::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        true
    }
}

pub unsafe fn PrintVirtualObjects(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    frame: *const DeoptFrame,
    max_node_id: i32,
) {
    if !(*v8_flags.p()).trace_deopt_verbose.to_bool() {
        return;
    }
    {
        rt::temp!(t_1, set_usize);
        rt::temp!(t_2, set_BasicBlock_ptr);
        set_usize::ctor(t_1.p());
        PrintVerticalArrows(
            os,
            targets,
            t_1.live(),
            {
                set_BasicBlock_ptr::ctor(t_2.p());
                t_2.live()
            },
            false,
        );
    }
    PrintPadding_u32(os, max_node_id as u32, 0);
    op_shl_char_traits_i8_i8_ptr(os, c"  │       VOs : { ".as_ptr());
    let virtual_objects = DeoptFrame::GetVirtualObjects(frame);
    let mut begin_1 = virtual_objects.begin();
    let end_1 = virtual_objects.end();
    while begin_1.op_ne(end_1) {
        let vo = *VirtualObjectList_Iterator_::op_deref(&raw mut begin_1);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_PrintNodeLabel_ref(os, &PrintNodeLabel::new(vo as *const NodeBase)),
            c"=".as_ptr(),
        );
        PrintVirtualObject(os, vo);
        op_shl_char_traits_i8_i8_ptr(os, c";".as_ptr());
        VirtualObjectList_Iterator_::op_inc(&raw mut begin_1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}\n".as_ptr());
}

pub unsafe fn PrintDeoptInfoInputLocation(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    deopt_info: *mut DeoptInfo,
    max_node_id: i32,
) {
}

pub unsafe fn RecursivePrintEagerDeopt(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    frame: *const DeoptFrame,
    max_node_id: i32,
    current_input_location: *mut *mut InputLocation,
) {
    if !DeoptFrame::parent_const(frame).is_null() {
        {
            rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), targets);
            RecursivePrintEagerDeopt(
                os,
                t_1.live(),
                DeoptFrame::parent_const(frame),
                max_node_id,
                current_input_location,
            );
        }
    }
    {
        rt::temp!(t_2, set_usize);
        rt::temp!(t_3, set_BasicBlock_ptr);
        set_usize::ctor(t_2.p());
        PrintVerticalArrows(
            os,
            targets,
            t_2.live(),
            {
                set_BasicBlock_ptr::ctor(t_3.p());
                t_3.live()
            },
            false,
        );
    }
    PrintPadding_u32(os, max_node_id as u32, 0);
    if DeoptFrame::parent_const(frame).is_null() {
        op_shl_char_traits_i8_i8_ptr(os, c"  ↱ eager ".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c"  │       ".as_ptr());
    }
    PrintSingleDeoptFrame(os, frame, current_input_location, std::ptr::null_mut::<LazyDeoptInfo>());
    op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
    {
        rt::temp!(t_4, __Cr_vector_BasicBlock_ptr_65289);
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_4.p(), targets);
        PrintVirtualObjects(os, t_4.live(), frame, max_node_id);
    }
}

pub unsafe fn PrintEagerDeopt(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    node: *mut NodeBase,
    max_node_id: i32,
) {
    let deopt_info = NodeBase::eager_deopt_info(node);
    let mut current_input_location: *mut InputLocation = std::ptr::null_mut::<InputLocation>();
    if DeoptInfo::has_input_locations(deopt_info as *const DeoptInfo) {
        current_input_location = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
    }
    {
        rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), targets);
        PrintDeoptInfoInputLocation(os, t_1.live(), deopt_info as *mut DeoptInfo, max_node_id);
    }
    {
        rt::temp!(t_2, __Cr_vector_BasicBlock_ptr_65289);
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_2.p(), targets);
        RecursivePrintEagerDeopt(
            os,
            t_2.live(),
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            max_node_id,
            &raw mut current_input_location,
        );
    }
}

pub unsafe fn MaybePrintEagerDeopt(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    node: *mut NodeBase,
    max_node_id: i32,
) {
    if NodeBase::properties(node).has_eager_deopt_info() {
        {
            rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), targets);
            PrintEagerDeopt(os, t_1.live(), node, max_node_id);
        }
    }
}

pub unsafe fn RecursivePrintLazyDeopt(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    frame: *const DeoptFrame,
    max_node_id: i32,
    current_input_location: *mut *mut InputLocation,
) {
    if !DeoptFrame::parent_const(frame).is_null() {
        {
            rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), targets);
            RecursivePrintLazyDeopt(
                os,
                t_1.live(),
                DeoptFrame::parent_const(frame),
                max_node_id,
                current_input_location,
            );
        }
    }
    {
        rt::temp!(t_2, set_usize);
        rt::temp!(t_3, set_BasicBlock_ptr);
        set_usize::ctor(t_2.p());
        PrintVerticalArrows(
            os,
            targets,
            t_2.live(),
            {
                set_BasicBlock_ptr::ctor(t_3.p());
                t_3.live()
            },
            false,
        );
    }
    PrintPadding_u32(os, max_node_id as u32, 0);
    op_shl_char_traits_i8_i8_ptr(os, c"  │      ".as_ptr());
    PrintSingleDeoptFrame(os, frame, current_input_location, std::ptr::null_mut::<LazyDeoptInfo>());
    op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
    {
        rt::temp!(t_4, __Cr_vector_BasicBlock_ptr_65289);
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_4.p(), targets);
        PrintVirtualObjects(os, t_4.live(), frame, max_node_id);
    }
}

pub unsafe fn PrintLazyDeopt<NodeT: Copy>(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    node: *mut NodeT,
    max_node_id: i32,
) {
    let deopt_info = NodeBase::lazy_deopt_info(node as *mut NodeBase);
    let mut current_input_location: *mut InputLocation = std::ptr::null_mut::<InputLocation>();
    if DeoptInfo::has_input_locations(deopt_info as *const DeoptInfo) {
        current_input_location = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
    }
    {
        rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), targets);
        PrintDeoptInfoInputLocation(os, t_1.live(), deopt_info as *mut DeoptInfo, max_node_id);
    }
    let top_frame = DeoptInfo::top_frame(deopt_info as *mut DeoptInfo) as *const DeoptFrame;
    if !DeoptFrame::parent_const(top_frame).is_null() {
        {
            rt::temp!(t_2, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_2.p(), targets);
            RecursivePrintLazyDeopt(
                os,
                t_2.live(),
                DeoptFrame::parent_const(top_frame),
                max_node_id,
                &raw mut current_input_location,
            );
        }
    }
    {
        rt::temp!(t_3, set_usize);
        rt::temp!(t_4, set_BasicBlock_ptr);
        set_usize::ctor(t_3.p());
        PrintVerticalArrows(
            os,
            targets,
            t_3.live(),
            {
                set_BasicBlock_ptr::ctor(t_4.p());
                t_4.live()
            },
            false,
        );
    }
    PrintPadding_u32(os, max_node_id as u32, 0);
    op_shl_char_traits_i8_i8_ptr(os, c"  ↳ lazy ".as_ptr());
    PrintSingleDeoptFrame(os, top_frame, &raw mut current_input_location, deopt_info);
    op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
    {
        rt::temp!(t_5, __Cr_vector_BasicBlock_ptr_65289);
        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_5.p(), targets);
        PrintVirtualObjects(os, t_5.live(), top_frame, max_node_id);
    }
}

pub unsafe fn PrintExceptionHandlerPoint<NodeT: Copy>(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    node: *mut NodeT,
    max_node_id: i32,
) {
    // If no handler info, then we cannot throw.
    let info = NodeBase::exception_handler_info(node as *mut NodeBase);
    if !ExceptionHandlerInfo::HasExceptionHandler(info) || ExceptionHandlerInfo::ShouldLazyDeopt(info) {
        return;
    }
    let block = ExceptionHandlerInfo::catch_block(info);
    if !BasicBlock::has_phi(block) {
        {
            rt::temp!(t_1, set_usize);
            rt::temp!(t_2, set_BasicBlock_ptr);
            set_usize::ctor(t_1.p());
            PrintVerticalArrows(
                os,
                targets,
                t_1.live(),
                {
                    set_BasicBlock_ptr::ctor(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        PrintPadding_u32(os, max_node_id as u32, 0);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"  ↳ throw (b".as_ptr()), BasicBlock::id(block)),
            c")\n".as_ptr(),
        );
        return;
    }
    let first_phi = <ThreadedListBase<Phi>>::first(BasicBlock::phis(block));
    rt::check!(!first_phi.is_null(), V8_Fatal, c"(first_phi) != nullptr");
    let handler_offset = MergePointInterpreterFrameState::merge_offset(Phi::merge_state(first_phi));
    // The exception handler liveness should be a subset of lazy_deopt_info one.
    let mut liveness =
        CompactInterpreterFrameState::liveness(MergePointInterpreterFrameState::frame_state(BasicBlock::state(block)));
    let lazy_frame = LazyDeoptInfo::GetFrameForExceptionHandler(NodeBase::lazy_deopt_info(node as *mut NodeBase), info);
    {
        rt::temp!(t_3, set_usize);
        rt::temp!(t_4, set_BasicBlock_ptr);
        set_usize::ctor(t_3.p());
        PrintVerticalArrows(
            os,
            targets,
            t_3.live(),
            {
                set_BasicBlock_ptr::ctor(t_4.p());
                t_4.live()
            },
            false,
        );
    }
    PrintPadding_u32(os, max_node_id as u32, 0);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_u32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"  ↳ throw @".as_ptr()), handler_offset),
                c" (b".as_ptr(),
            ),
            BasicBlock::id(block),
        ),
        c") : {".as_ptr(),
    );
    let mut first = true;
    CompactInterpreterFrameState::maglev_ForEachValue_MaglevCompilationUnit_ref_Lambda_ref_const_189_35e25::<NodeT>(
        InterpretedDeoptFrame::frame_state(lazy_frame),
        InterpretedDeoptFrame::unit(lazy_frame),
        &mut PrintExceptionHandlerPoint_Lambda::<NodeT> {
            liveness: &raw mut liveness,
            first: &raw mut first,
            os,
            _of: std::marker::PhantomData,
        },
    );
    op_shl_char_traits_i8_i8_ptr(os, c"}\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExceptionHandlerPoint_Lambda<NodeT> {
    pub liveness: *mut *const BytecodeLivenessState,
    pub first: *mut bool,
    pub os: *mut ostream,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PrintExceptionHandlerPoint_Lambda<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        if !reg.is_parameter() && !BytecodeLivenessState::RegisterIsLive(*(*this).liveness, reg.index()) {
            // Skip, since not live at the handler offset.
            return;
        }
        if *(*this).first {
            *(*this).first = false;
        } else {
            op_shl_char_traits_i8_i8_ptr((*this).os, c", ".as_ptr());
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_PrintNodeLabel_ref(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8((*this).os, {
                        Register::ToString(t_1.p(), &raw const reg);
                        t_1.live()
                    }),
                    c":".as_ptr(),
                ),
                &PrintNodeLabel::new(&raw const (*node).base.base),
            );
        }
    }
}

pub unsafe fn MaybePrintLazyDeoptOrExceptionHandler(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    node: *mut NodeBase,
    max_node_id: i32,
) {
    match NodeBase::opcode(node) {
        opcode::kAssertInt32 => {}
        opcode::kAssertRangeInt32 => {}
        opcode::kAssertRangeFloat64 => {}
        opcode::kCheckDynamicValue => {}
        opcode::kCheckInt32IsSmi => {}
        opcode::kCheckUint32IsSmi => {}
        opcode::kCheckIntPtrIsSmi => {}
        opcode::kCheckFloat64IsSmi => {}
        opcode::kCheckHoleyFloat64IsSmi => {}
        opcode::kCheckHeapObject => {}
        opcode::kCheckInt32Condition => {}
        opcode::kCheckCacheIndicesNotCleared => {}
        opcode::kCheckJSDataViewBounds => {}
        opcode::kCheckTypedArrayBounds => {}
        opcode::kCheckTypedArrayValid => {}
        opcode::kCheckMaps => {}
        opcode::kCheckHomomorphicMap => {}
        opcode::kCheckMapsWithMigrationAndDeopt => {}
        opcode::kCheckMapsWithMigration => {}
        opcode::kCheckMapsWithAlreadyLoadedMap => {}
        opcode::kCheckDetectableCallable => {}
        opcode::kCheckJSReceiverOrNullOrUndefined => {}
        opcode::kCheckNotHole => {}
        opcode::kCheckNotUndefined => {}
        opcode::kCheckHoleyFloat64NotHoleOrUndefined => {}
        opcode::kCheckNumber => {}
        opcode::kCheckSmi => {}
        opcode::kCheckString => {}
        opcode::kCheckStringOrStringWrapper => {}
        opcode::kCheckStringOrOddball => {}
        opcode::kCheckSymbol => {}
        opcode::kCheckValue => {}
        opcode::kCheckValueEqualsInt32 => {}
        opcode::kCheckFloat64SameValue => {}
        opcode::kCheckValueEqualsString => {}
        opcode::kCheckInstanceType => {}
        opcode::kDead => {}
        opcode::kDebugBreak => {}
        opcode::kRetain => {}
        opcode::kMajorGCForCompilerTesting => {}
        opcode::kFunctionEntryStackCheck => {
            rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), targets);
            PrintLazyDeopt::<FunctionEntryStackCheck>(
                os,
                t_1.live(),
                NodeBase::Cast::<FunctionEntryStackCheck>(node),
                max_node_id,
            );
        }
        opcode::kGeneratorStore => {}
        opcode::kStoreMap => {}
        opcode::kStoreFixedArrayElementWithWriteBarrier => {}
        opcode::kStoreFixedArrayElementNoWriteBarrier => {}
        opcode::kStoreFixedDoubleArrayElement => {}
        opcode::kStoreFixedDoubleArrayHole => {}
        opcode::kStoreFixedHoleyDoubleArrayElement => {}
        opcode::kStoreInt32 => {}
        opcode::kStoreFloat64 => {}
        opcode::kStoreIntTypedArrayElement => {}
        opcode::kStoreDoubleTypedArrayElement => {}
        opcode::kStoreIntConstantTypedArrayElement => {}
        opcode::kStoreDoubleConstantTypedArrayElement => {}
        opcode::kStoreInt32DataViewElement => {}
        opcode::kStoreDoubleDataViewElement => {}
        opcode::kStoreTaggedFieldNoWriteBarrier => {}
        opcode::kStoreTaggedFieldWithWriteBarrier => {}
        opcode::kStoreSmiContextCell => {}
        opcode::kStoreInt32ContextCell => {}
        opcode::kStoreFloat64ContextCell => {}
        opcode::kStoreContextSlotWithWriteBarrier => {
            rt::temp!(t_2, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_2.p(), targets);
            PrintLazyDeopt::<StoreContextSlotWithWriteBarrier>(
                os,
                t_2.live(),
                NodeBase::Cast::<StoreContextSlotWithWriteBarrier>(node),
                max_node_id,
            );
        }
        opcode::kStoreTrustedPointerFieldWithWriteBarrier => {}
        opcode::kHandleNoHeapWritesInterrupt => {
            rt::temp!(t_3, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_3.p(), targets);
            PrintLazyDeopt::<HandleNoHeapWritesInterrupt>(
                os,
                t_3.live(),
                NodeBase::Cast::<HandleNoHeapWritesInterrupt>(node),
                max_node_id,
            );
        }
        opcode::kReduceInterruptBudgetForLoop => {
            rt::temp!(t_4, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_4.p(), targets);
            PrintLazyDeopt::<ReduceInterruptBudgetForLoop>(
                os,
                t_4.live(),
                NodeBase::Cast::<ReduceInterruptBudgetForLoop>(node),
                max_node_id,
            );
        }
        opcode::kReduceInterruptBudgetForReturn => {}
        opcode::kThrowReferenceErrorIfTdzHole => {
            {
                rt::temp!(t_5, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_5.p(), targets);
                PrintLazyDeopt::<ThrowReferenceErrorIfTdzHole>(
                    os,
                    t_5.live(),
                    NodeBase::Cast::<ThrowReferenceErrorIfTdzHole>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_6, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_6.p(), targets);
                PrintExceptionHandlerPoint::<ThrowReferenceErrorIfTdzHole>(
                    os,
                    t_6.live(),
                    NodeBase::Cast::<ThrowReferenceErrorIfTdzHole>(node),
                    max_node_id,
                );
            }
        }
        opcode::kThrowSuperNotCalledIfTdzHole => {
            {
                rt::temp!(t_7, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_7.p(), targets);
                PrintLazyDeopt::<ThrowSuperNotCalledIfTdzHole>(
                    os,
                    t_7.live(),
                    NodeBase::Cast::<ThrowSuperNotCalledIfTdzHole>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_8, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_8.p(), targets);
                PrintExceptionHandlerPoint::<ThrowSuperNotCalledIfTdzHole>(
                    os,
                    t_8.live(),
                    NodeBase::Cast::<ThrowSuperNotCalledIfTdzHole>(node),
                    max_node_id,
                );
            }
        }
        opcode::kThrowSuperAlreadyCalledIfNotTdzHole => {
            {
                rt::temp!(t_9, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_9.p(), targets);
                PrintLazyDeopt::<ThrowSuperAlreadyCalledIfNotTdzHole>(
                    os,
                    t_9.live(),
                    NodeBase::Cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_10, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_10.p(), targets);
                PrintExceptionHandlerPoint::<ThrowSuperAlreadyCalledIfNotTdzHole>(
                    os,
                    t_10.live(),
                    NodeBase::Cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(node),
                    max_node_id,
                );
            }
        }
        opcode::kThrowIfNotCallable => {
            {
                rt::temp!(t_11, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_11.p(), targets);
                PrintLazyDeopt::<ThrowIfNotCallable>(
                    os,
                    t_11.live(),
                    NodeBase::Cast::<ThrowIfNotCallable>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_12, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_12.p(), targets);
                PrintExceptionHandlerPoint::<ThrowIfNotCallable>(
                    os,
                    t_12.live(),
                    NodeBase::Cast::<ThrowIfNotCallable>(node),
                    max_node_id,
                );
            }
        }
        opcode::kThrowIfNotSuperConstructor => {
            {
                rt::temp!(t_13, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_13.p(), targets);
                PrintLazyDeopt::<ThrowIfNotSuperConstructor>(
                    os,
                    t_13.live(),
                    NodeBase::Cast::<ThrowIfNotSuperConstructor>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_14, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_14.p(), targets);
                PrintExceptionHandlerPoint::<ThrowIfNotSuperConstructor>(
                    os,
                    t_14.live(),
                    NodeBase::Cast::<ThrowIfNotSuperConstructor>(node),
                    max_node_id,
                );
            }
        }
        opcode::kTransitionElementsKindOrCheckMap => {}
        opcode::kSetContinuationPreservedEmbedderData => {}
        opcode::kFulfillPromise => {}
        opcode::kCheckMaglevType => {}
        opcode::kTrap => {}
        opcode::kConstantGapMove => {}
        opcode::kGapMove => {}
        opcode::kTransitionAndStoreArrayElement => {}
        opcode::kTurbofanStaticAssert => {}
        opcode::kAssertPeeled => {}
        opcode::kAssertEscapeAnalysisElided => {}
        opcode::kAssumeMap => {}
        opcode::kAssumeType => {}
        opcode::kIdentity => {}
        opcode::kDeadValue => {}
        opcode::kAllocationBlock => {}
        opcode::kArgumentsElements => {}
        opcode::kArgumentsLength => {}
        opcode::kRestLength => {}
        opcode::kCall => {
            {
                rt::temp!(t_15, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_15.p(), targets);
                PrintLazyDeopt::<Call>(os, t_15.live(), NodeBase::Cast::<Call>(node), max_node_id);
            }
            {
                rt::temp!(t_16, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_16.p(), targets);
                PrintExceptionHandlerPoint::<Call>(os, t_16.live(), NodeBase::Cast::<Call>(node), max_node_id);
            }
        }
        opcode::kCallBuiltin => {
            {
                rt::temp!(t_17, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_17.p(), targets);
                PrintLazyDeopt::<CallBuiltin>(os, t_17.live(), NodeBase::Cast::<CallBuiltin>(node), max_node_id);
            }
            {
                rt::temp!(t_18, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_18.p(), targets);
                PrintExceptionHandlerPoint::<CallBuiltin>(
                    os,
                    t_18.live(),
                    NodeBase::Cast::<CallBuiltin>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallForwardVarargs => {
            {
                rt::temp!(t_19, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_19.p(), targets);
                PrintLazyDeopt::<CallForwardVarargs>(
                    os,
                    t_19.live(),
                    NodeBase::Cast::<CallForwardVarargs>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_20, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_20.p(), targets);
                PrintExceptionHandlerPoint::<CallForwardVarargs>(
                    os,
                    t_20.live(),
                    NodeBase::Cast::<CallForwardVarargs>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallRuntime => {
            {
                rt::temp!(t_21, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_21.p(), targets);
                PrintLazyDeopt::<CallRuntime>(os, t_21.live(), NodeBase::Cast::<CallRuntime>(node), max_node_id);
            }
            {
                rt::temp!(t_22, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_22.p(), targets);
                PrintExceptionHandlerPoint::<CallRuntime>(
                    os,
                    t_22.live(),
                    NodeBase::Cast::<CallRuntime>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallWithArrayLike => {
            {
                rt::temp!(t_23, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_23.p(), targets);
                PrintLazyDeopt::<CallWithArrayLike>(
                    os,
                    t_23.live(),
                    NodeBase::Cast::<CallWithArrayLike>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_24, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_24.p(), targets);
                PrintExceptionHandlerPoint::<CallWithArrayLike>(
                    os,
                    t_24.live(),
                    NodeBase::Cast::<CallWithArrayLike>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallWithSpread => {
            {
                rt::temp!(t_25, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_25.p(), targets);
                PrintLazyDeopt::<CallWithSpread>(os, t_25.live(), NodeBase::Cast::<CallWithSpread>(node), max_node_id);
            }
            {
                rt::temp!(t_26, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_26.p(), targets);
                PrintExceptionHandlerPoint::<CallWithSpread>(
                    os,
                    t_26.live(),
                    NodeBase::Cast::<CallWithSpread>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallKnownApiFunction => {
            {
                rt::temp!(t_27, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_27.p(), targets);
                PrintLazyDeopt::<CallKnownApiFunction>(
                    os,
                    t_27.live(),
                    NodeBase::Cast::<CallKnownApiFunction>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_28, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_28.p(), targets);
                PrintExceptionHandlerPoint::<CallKnownApiFunction>(
                    os,
                    t_28.live(),
                    NodeBase::Cast::<CallKnownApiFunction>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallKnownBuiltin => {
            {
                rt::temp!(t_29, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_29.p(), targets);
                PrintLazyDeopt::<CallKnownBuiltin>(
                    os,
                    t_29.live(),
                    NodeBase::Cast::<CallKnownBuiltin>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_30, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_30.p(), targets);
                PrintExceptionHandlerPoint::<CallKnownBuiltin>(
                    os,
                    t_30.live(),
                    NodeBase::Cast::<CallKnownBuiltin>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallKnownJSFunction => {
            {
                rt::temp!(t_31, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_31.p(), targets);
                PrintLazyDeopt::<CallKnownJSFunction>(
                    os,
                    t_31.live(),
                    NodeBase::Cast::<CallKnownJSFunction>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_32, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_32.p(), targets);
                PrintExceptionHandlerPoint::<CallKnownJSFunction>(
                    os,
                    t_32.live(),
                    NodeBase::Cast::<CallKnownJSFunction>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCallSelf => {
            {
                rt::temp!(t_33, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_33.p(), targets);
                PrintLazyDeopt::<CallSelf>(os, t_33.live(), NodeBase::Cast::<CallSelf>(node), max_node_id);
            }
            {
                rt::temp!(t_34, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_34.p(), targets);
                PrintExceptionHandlerPoint::<CallSelf>(os, t_34.live(), NodeBase::Cast::<CallSelf>(node), max_node_id);
            }
        }
        opcode::kConstruct => {
            {
                rt::temp!(t_35, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_35.p(), targets);
                PrintLazyDeopt::<Construct>(os, t_35.live(), NodeBase::Cast::<Construct>(node), max_node_id);
            }
            {
                rt::temp!(t_36, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_36.p(), targets);
                PrintExceptionHandlerPoint::<Construct>(
                    os,
                    t_36.live(),
                    NodeBase::Cast::<Construct>(node),
                    max_node_id,
                );
            }
        }
        opcode::kConstructForwardVarargs => {
            {
                rt::temp!(t_37, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_37.p(), targets);
                PrintLazyDeopt::<ConstructForwardVarargs>(
                    os,
                    t_37.live(),
                    NodeBase::Cast::<ConstructForwardVarargs>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_38, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_38.p(), targets);
                PrintExceptionHandlerPoint::<ConstructForwardVarargs>(
                    os,
                    t_38.live(),
                    NodeBase::Cast::<ConstructForwardVarargs>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCheckConstructResult => {}
        opcode::kCheckDerivedConstructResult => {
            {
                rt::temp!(t_39, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_39.p(), targets);
                PrintLazyDeopt::<CheckDerivedConstructResult>(
                    os,
                    t_39.live(),
                    NodeBase::Cast::<CheckDerivedConstructResult>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_40, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_40.p(), targets);
                PrintExceptionHandlerPoint::<CheckDerivedConstructResult>(
                    os,
                    t_40.live(),
                    NodeBase::Cast::<CheckDerivedConstructResult>(node),
                    max_node_id,
                );
            }
        }
        opcode::kConstructWithSpread => {
            {
                rt::temp!(t_41, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_41.p(), targets);
                PrintLazyDeopt::<ConstructWithSpread>(
                    os,
                    t_41.live(),
                    NodeBase::Cast::<ConstructWithSpread>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_42, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_42.p(), targets);
                PrintExceptionHandlerPoint::<ConstructWithSpread>(
                    os,
                    t_42.live(),
                    NodeBase::Cast::<ConstructWithSpread>(node),
                    max_node_id,
                );
            }
        }
        opcode::kConvertReceiver => {}
        opcode::kConvertHoleToUndefined => {}
        opcode::kCreateArrayLiteral => {
            {
                rt::temp!(t_43, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_43.p(), targets);
                PrintLazyDeopt::<CreateArrayLiteral>(
                    os,
                    t_43.live(),
                    NodeBase::Cast::<CreateArrayLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_44, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_44.p(), targets);
                PrintExceptionHandlerPoint::<CreateArrayLiteral>(
                    os,
                    t_44.live(),
                    NodeBase::Cast::<CreateArrayLiteral>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCreateShallowArrayLiteral => {
            {
                rt::temp!(t_45, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_45.p(), targets);
                PrintLazyDeopt::<CreateShallowArrayLiteral>(
                    os,
                    t_45.live(),
                    NodeBase::Cast::<CreateShallowArrayLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_46, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_46.p(), targets);
                PrintExceptionHandlerPoint::<CreateShallowArrayLiteral>(
                    os,
                    t_46.live(),
                    NodeBase::Cast::<CreateShallowArrayLiteral>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCreateObjectLiteral => {
            {
                rt::temp!(t_47, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_47.p(), targets);
                PrintLazyDeopt::<CreateObjectLiteral>(
                    os,
                    t_47.live(),
                    NodeBase::Cast::<CreateObjectLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_48, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_48.p(), targets);
                PrintExceptionHandlerPoint::<CreateObjectLiteral>(
                    os,
                    t_48.live(),
                    NodeBase::Cast::<CreateObjectLiteral>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCreateShallowObjectLiteral => {
            {
                rt::temp!(t_49, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_49.p(), targets);
                PrintLazyDeopt::<CreateShallowObjectLiteral>(
                    os,
                    t_49.live(),
                    NodeBase::Cast::<CreateShallowObjectLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_50, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_50.p(), targets);
                PrintExceptionHandlerPoint::<CreateShallowObjectLiteral>(
                    os,
                    t_50.live(),
                    NodeBase::Cast::<CreateShallowObjectLiteral>(node),
                    max_node_id,
                );
            }
        }
        opcode::kCreateFunctionContext => {
            rt::temp!(t_51, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_51.p(), targets);
            PrintLazyDeopt::<CreateFunctionContext>(
                os,
                t_51.live(),
                NodeBase::Cast::<CreateFunctionContext>(node),
                max_node_id,
            );
        }
        opcode::kCreateClosure => {}
        opcode::kFastCreateClosure => {
            rt::temp!(t_52, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_52.p(), targets);
            PrintLazyDeopt::<FastCreateClosure>(
                os,
                t_52.live(),
                NodeBase::Cast::<FastCreateClosure>(node),
                max_node_id,
            );
        }
        opcode::kCreateRegExpLiteral => {
            {
                rt::temp!(t_53, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_53.p(), targets);
                PrintLazyDeopt::<CreateRegExpLiteral>(
                    os,
                    t_53.live(),
                    NodeBase::Cast::<CreateRegExpLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_54, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_54.p(), targets);
                PrintExceptionHandlerPoint::<CreateRegExpLiteral>(
                    os,
                    t_54.live(),
                    NodeBase::Cast::<CreateRegExpLiteral>(node),
                    max_node_id,
                );
            }
        }
        opcode::kDeleteProperty => {
            {
                rt::temp!(t_55, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_55.p(), targets);
                PrintLazyDeopt::<DeleteProperty>(os, t_55.live(), NodeBase::Cast::<DeleteProperty>(node), max_node_id);
            }
            {
                rt::temp!(t_56, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_56.p(), targets);
                PrintExceptionHandlerPoint::<DeleteProperty>(
                    os,
                    t_56.live(),
                    NodeBase::Cast::<DeleteProperty>(node),
                    max_node_id,
                );
            }
        }
        opcode::kEnsureWritableFastElements => {}
        opcode::kExtendPropertiesBackingStore => {}
        opcode::kInlinedAllocation => {}
        opcode::kForInPrepare => {}
        opcode::kForInNext => {
            {
                rt::temp!(t_57, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_57.p(), targets);
                PrintLazyDeopt::<ForInNext>(os, t_57.live(), NodeBase::Cast::<ForInNext>(node), max_node_id);
            }
            {
                rt::temp!(t_58, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_58.p(), targets);
                PrintExceptionHandlerPoint::<ForInNext>(
                    os,
                    t_58.live(),
                    NodeBase::Cast::<ForInNext>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGeneratorRestoreRegister => {}
        opcode::kGetIterator => {
            {
                rt::temp!(t_59, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_59.p(), targets);
                PrintLazyDeopt::<GetIterator>(os, t_59.live(), NodeBase::Cast::<GetIterator>(node), max_node_id);
            }
            {
                rt::temp!(t_60, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_60.p(), targets);
                PrintExceptionHandlerPoint::<GetIterator>(
                    os,
                    t_60.live(),
                    NodeBase::Cast::<GetIterator>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGetSecondReturnedValue => {}
        opcode::kGetTemplateObject => {
            {
                rt::temp!(t_61, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_61.p(), targets);
                PrintLazyDeopt::<GetTemplateObject>(
                    os,
                    t_61.live(),
                    NodeBase::Cast::<GetTemplateObject>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_62, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_62.p(), targets);
                PrintExceptionHandlerPoint::<GetTemplateObject>(
                    os,
                    t_62.live(),
                    NodeBase::Cast::<GetTemplateObject>(node),
                    max_node_id,
                );
            }
        }
        opcode::kHasInPrototypeChain => {
            {
                rt::temp!(t_63, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_63.p(), targets);
                PrintLazyDeopt::<HasInPrototypeChain>(
                    os,
                    t_63.live(),
                    NodeBase::Cast::<HasInPrototypeChain>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_64, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_64.p(), targets);
                PrintExceptionHandlerPoint::<HasInPrototypeChain>(
                    os,
                    t_64.live(),
                    NodeBase::Cast::<HasInPrototypeChain>(node),
                    max_node_id,
                );
            }
        }
        opcode::kInitialValue => {}
        opcode::kLoadTaggedField => {}
        opcode::kLoadContextSlotNoCells => {}
        opcode::kLoadContextSlot => {}
        opcode::kLoadFloat64 => {}
        opcode::kLoadInt32 => {}
        opcode::kLoadTaggedFieldByFieldIndex => {}
        opcode::kLoadFixedArrayElement => {}
        opcode::kLoadFixedDoubleArrayElement => {}
        opcode::kLoadHoleyFixedDoubleArrayElement => {}
        opcode::kLoadInt32DataViewElement => {}
        opcode::kLoadUint32DataViewElement => {}
        opcode::kLoadDoubleDataViewElement => {}
        opcode::kLoadTypedArrayLength => {}
        opcode::kLoadDataViewByteLength => {}
        opcode::kLoadDataViewDataPointer => {}
        opcode::kLoadSignedIntTypedArrayElement => {}
        opcode::kLoadUnsignedIntTypedArrayElement => {}
        opcode::kLoadDoubleTypedArrayElement => {}
        opcode::kLoadSignedIntConstantTypedArrayElement => {}
        opcode::kLoadUnsignedIntConstantTypedArrayElement => {}
        opcode::kLoadDoubleConstantTypedArrayElement => {}
        opcode::kLoadEnumCacheLength => {}
        opcode::kLoadGlobal => {
            {
                rt::temp!(t_65, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_65.p(), targets);
                PrintLazyDeopt::<LoadGlobal>(os, t_65.live(), NodeBase::Cast::<LoadGlobal>(node), max_node_id);
            }
            {
                rt::temp!(t_66, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_66.p(), targets);
                PrintExceptionHandlerPoint::<LoadGlobal>(
                    os,
                    t_66.live(),
                    NodeBase::Cast::<LoadGlobal>(node),
                    max_node_id,
                );
            }
        }
        opcode::kLoadNamedGeneric => {
            {
                rt::temp!(t_67, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_67.p(), targets);
                PrintLazyDeopt::<LoadNamedGeneric>(
                    os,
                    t_67.live(),
                    NodeBase::Cast::<LoadNamedGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_68, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_68.p(), targets);
                PrintExceptionHandlerPoint::<LoadNamedGeneric>(
                    os,
                    t_68.live(),
                    NodeBase::Cast::<LoadNamedGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kLoadNamedFromSuperGeneric => {
            {
                rt::temp!(t_69, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_69.p(), targets);
                PrintLazyDeopt::<LoadNamedFromSuperGeneric>(
                    os,
                    t_69.live(),
                    NodeBase::Cast::<LoadNamedFromSuperGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_70, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_70.p(), targets);
                PrintExceptionHandlerPoint::<LoadNamedFromSuperGeneric>(
                    os,
                    t_70.live(),
                    NodeBase::Cast::<LoadNamedFromSuperGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kLoadDictionaryField => {
            {
                rt::temp!(t_71, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_71.p(), targets);
                PrintLazyDeopt::<LoadDictionaryField>(
                    os,
                    t_71.live(),
                    NodeBase::Cast::<LoadDictionaryField>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_72, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_72.p(), targets);
                PrintExceptionHandlerPoint::<LoadDictionaryField>(
                    os,
                    t_72.live(),
                    NodeBase::Cast::<LoadDictionaryField>(node),
                    max_node_id,
                );
            }
        }
        opcode::kMaybeGrowFastElements => {}
        opcode::kMigrateMapIfNeeded => {}
        opcode::kSetNamedGeneric => {
            {
                rt::temp!(t_73, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_73.p(), targets);
                PrintLazyDeopt::<SetNamedGeneric>(
                    os,
                    t_73.live(),
                    NodeBase::Cast::<SetNamedGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_74, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_74.p(), targets);
                PrintExceptionHandlerPoint::<SetNamedGeneric>(
                    os,
                    t_74.live(),
                    NodeBase::Cast::<SetNamedGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kDefineNamedOwnGeneric => {
            {
                rt::temp!(t_75, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_75.p(), targets);
                PrintLazyDeopt::<DefineNamedOwnGeneric>(
                    os,
                    t_75.live(),
                    NodeBase::Cast::<DefineNamedOwnGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_76, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_76.p(), targets);
                PrintExceptionHandlerPoint::<DefineNamedOwnGeneric>(
                    os,
                    t_76.live(),
                    NodeBase::Cast::<DefineNamedOwnGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kStoreInArrayLiteralGeneric => {
            {
                rt::temp!(t_77, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_77.p(), targets);
                PrintLazyDeopt::<StoreInArrayLiteralGeneric>(
                    os,
                    t_77.live(),
                    NodeBase::Cast::<StoreInArrayLiteralGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_78, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_78.p(), targets);
                PrintExceptionHandlerPoint::<StoreInArrayLiteralGeneric>(
                    os,
                    t_78.live(),
                    NodeBase::Cast::<StoreInArrayLiteralGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kStoreGlobal => {
            {
                rt::temp!(t_79, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_79.p(), targets);
                PrintLazyDeopt::<StoreGlobal>(os, t_79.live(), NodeBase::Cast::<StoreGlobal>(node), max_node_id);
            }
            {
                rt::temp!(t_80, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_80.p(), targets);
                PrintExceptionHandlerPoint::<StoreGlobal>(
                    os,
                    t_80.live(),
                    NodeBase::Cast::<StoreGlobal>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGetKeyedGeneric => {
            {
                rt::temp!(t_81, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_81.p(), targets);
                PrintLazyDeopt::<GetKeyedGeneric>(
                    os,
                    t_81.live(),
                    NodeBase::Cast::<GetKeyedGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_82, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_82.p(), targets);
                PrintExceptionHandlerPoint::<GetKeyedGeneric>(
                    os,
                    t_82.live(),
                    NodeBase::Cast::<GetKeyedGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kSetKeyedGeneric => {
            {
                rt::temp!(t_83, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_83.p(), targets);
                PrintLazyDeopt::<SetKeyedGeneric>(
                    os,
                    t_83.live(),
                    NodeBase::Cast::<SetKeyedGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_84, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_84.p(), targets);
                PrintExceptionHandlerPoint::<SetKeyedGeneric>(
                    os,
                    t_84.live(),
                    NodeBase::Cast::<SetKeyedGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kDefineKeyedOwnGeneric => {
            {
                rt::temp!(t_85, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_85.p(), targets);
                PrintLazyDeopt::<DefineKeyedOwnGeneric>(
                    os,
                    t_85.live(),
                    NodeBase::Cast::<DefineKeyedOwnGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_86, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_86.p(), targets);
                PrintExceptionHandlerPoint::<DefineKeyedOwnGeneric>(
                    os,
                    t_86.live(),
                    NodeBase::Cast::<DefineKeyedOwnGeneric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kPhi => {}
        opcode::kRegisterInput => {}
        opcode::kCheckedInternalizedString => {}
        opcode::kTruncateCheckedNumberAsSafeIntToInt32 => {}
        opcode::kTruncateUnsafeNumberAsSafeIntToInt32 => {}
        opcode::kTruncateFloat64AsSafeIntToInt32 => {}
        opcode::kTruncateHoleyFloat64AsSafeIntToInt32 => {}
        opcode::kTruncateCheckedNumberOrOddballToInt32 => {}
        opcode::kTruncateUnsafeNumberOrOddballToInt32 => {}
        opcode::kTruncateFloat64ToInt32 => {}
        opcode::kTruncateHoleyFloat64ToInt32 => {}
        opcode::kTruncateUint32ToInt32 => {}
        opcode::kInt32ToUint8Clamped => {}
        opcode::kUint32ToUint8Clamped => {}
        opcode::kFloat64ToUint8Clamped => {}
        opcode::kCheckedNumberOrOddballToUint8Clamped => {}
        opcode::kInt32CountLeadingZeros => {}
        opcode::kTaggedCountLeadingZeros => {}
        opcode::kFloat64CountLeadingZeros => {}
        opcode::kIntPtrToBoolean => {}
        opcode::kCheckedNumberOrOddballToFloat64 => {}
        opcode::kCheckedNumberOrOddballToHoleyFloat64 => {}
        opcode::kUnsafeNumberOrOddballToFloat64 => {}
        opcode::kUnsafeNumberOrOddballToHoleyFloat64 => {}
        opcode::kUnsafeHoleyFloat64ToFloat64 => {}
        opcode::kUnsafeFloat64ToHoleyFloat64 => {}
        opcode::kFloat64ToSilencedFloat64 => {}
        opcode::kHoleyFloat64IsUndefinedOrHole => {}
        opcode::kLogicalNot => {}
        opcode::kSetPendingMessage => {}
        opcode::kStringAt => {}
        opcode::kStringEqual => {
            rt::temp!(t_87, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_87.p(), targets);
            PrintLazyDeopt::<StringEqual>(os, t_87.live(), NodeBase::Cast::<StringEqual>(node), max_node_id);
        }
        opcode::kStringLength => {}
        opcode::kStringConcat => {
            {
                rt::temp!(t_88, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_88.p(), targets);
                PrintLazyDeopt::<StringConcat>(os, t_88.live(), NodeBase::Cast::<StringConcat>(node), max_node_id);
            }
            {
                rt::temp!(t_89, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_89.p(), targets);
                PrintExceptionHandlerPoint::<StringConcat>(
                    os,
                    t_89.live(),
                    NodeBase::Cast::<StringConcat>(node),
                    max_node_id,
                );
            }
        }
        opcode::kStringIndexOf => {}
        opcode::kStringLocaleCompareIntl => {
            {
                rt::temp!(t_90, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_90.p(), targets);
                PrintLazyDeopt::<StringLocaleCompareIntl>(
                    os,
                    t_90.live(),
                    NodeBase::Cast::<StringLocaleCompareIntl>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_91, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_91.p(), targets);
                PrintExceptionHandlerPoint::<StringLocaleCompareIntl>(
                    os,
                    t_91.live(),
                    NodeBase::Cast::<StringLocaleCompareIntl>(node),
                    max_node_id,
                );
            }
        }
        opcode::kConsStringMap => {}
        opcode::kUnwrapStringWrapper => {}
        opcode::kToBoolean => {}
        opcode::kToBooleanLogicalNot => {}
        opcode::kAllocateElementsArray => {}
        opcode::kTaggedEqual => {}
        opcode::kTaggedNotEqual => {}
        opcode::kTestInstanceOf => {
            {
                rt::temp!(t_92, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_92.p(), targets);
                PrintLazyDeopt::<TestInstanceOf>(os, t_92.live(), NodeBase::Cast::<TestInstanceOf>(node), max_node_id);
            }
            {
                rt::temp!(t_93, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_93.p(), targets);
                PrintExceptionHandlerPoint::<TestInstanceOf>(
                    os,
                    t_93.live(),
                    NodeBase::Cast::<TestInstanceOf>(node),
                    max_node_id,
                );
            }
        }
        opcode::kTestUndetectable => {}
        opcode::kTestTypeOf => {}
        opcode::kToName => {
            {
                rt::temp!(t_94, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_94.p(), targets);
                PrintLazyDeopt::<ToName>(os, t_94.live(), NodeBase::Cast::<ToName>(node), max_node_id);
            }
            {
                rt::temp!(t_95, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_95.p(), targets);
                PrintExceptionHandlerPoint::<ToName>(os, t_95.live(), NodeBase::Cast::<ToName>(node), max_node_id);
            }
        }
        opcode::kToNumberOrNumeric => {
            {
                rt::temp!(t_96, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_96.p(), targets);
                PrintLazyDeopt::<ToNumberOrNumeric>(
                    os,
                    t_96.live(),
                    NodeBase::Cast::<ToNumberOrNumeric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_97, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_97.p(), targets);
                PrintExceptionHandlerPoint::<ToNumberOrNumeric>(
                    os,
                    t_97.live(),
                    NodeBase::Cast::<ToNumberOrNumeric>(node),
                    max_node_id,
                );
            }
        }
        opcode::kToObject => {
            {
                rt::temp!(t_98, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_98.p(), targets);
                PrintLazyDeopt::<ToObject>(os, t_98.live(), NodeBase::Cast::<ToObject>(node), max_node_id);
            }
            {
                rt::temp!(t_99, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_99.p(), targets);
                PrintExceptionHandlerPoint::<ToObject>(os, t_99.live(), NodeBase::Cast::<ToObject>(node), max_node_id);
            }
        }
        opcode::kToString => {
            {
                rt::temp!(t_100, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_100.p(), targets);
                PrintLazyDeopt::<ToString>(os, t_100.live(), NodeBase::Cast::<ToString>(node), max_node_id);
            }
            {
                rt::temp!(t_101, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_101.p(), targets);
                PrintExceptionHandlerPoint::<ToString>(os, t_101.live(), NodeBase::Cast::<ToString>(node), max_node_id);
            }
        }
        opcode::kTransitionElementsKind => {}
        opcode::kInt32ToString => {
            rt::temp!(t_102, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_102.p(), targets);
            PrintLazyDeopt::<Int32ToString>(os, t_102.live(), NodeBase::Cast::<Int32ToString>(node), max_node_id);
        }
        opcode::kFloat64ToString => {
            rt::temp!(t_103, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_103.p(), targets);
            PrintLazyDeopt::<Float64ToString>(os, t_103.live(), NodeBase::Cast::<Float64ToString>(node), max_node_id);
        }
        opcode::kSmiToString => {
            rt::temp!(t_104, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_104.p(), targets);
            PrintLazyDeopt::<SmiToString>(os, t_104.live(), NodeBase::Cast::<SmiToString>(node), max_node_id);
        }
        opcode::kNumberToString => {
            rt::temp!(t_105, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_105.p(), targets);
            PrintLazyDeopt::<NumberToString>(os, t_105.live(), NodeBase::Cast::<NumberToString>(node), max_node_id);
        }
        opcode::kUpdateJSArrayLength => {}
        opcode::kVirtualObject => {}
        opcode::kGetContinuationPreservedEmbedderData => {}
        opcode::kReturnedValue => {}
        opcode::kStringSlice => {}
        opcode::kStringSubstring => {}
        opcode::kHeapConstant => {}
        opcode::kFloat64Constant => {}
        opcode::kHoleyFloat64Constant => {}
        opcode::kInt32Constant => {}
        opcode::kUint32Constant => {}
        opcode::kIntPtrConstant => {}
        opcode::kRootConstant => {}
        opcode::kSmiConstant => {}
        opcode::kTaggedIndexConstant => {}
        opcode::kTrustedConstant => {}
        opcode::kChangeInt32ToFloat64 => {}
        opcode::kChangeInt32ToHoleyFloat64 => {}
        opcode::kChangeIntPtrToFloat64 => {}
        opcode::kChangeUint32ToFloat64 => {}
        opcode::kChangeUint32ToHoleyFloat64 => {}
        opcode::kChangeFloat64ToHoleyFloat64 => {}
        opcode::kCheckedFloat64ToInt32 => {}
        opcode::kCheckedFloat64ToUint32 => {}
        opcode::kCheckedFloat64ToSmiSizedInt32 => {}
        opcode::kCheckedHoleyFloat64ToSmiSizedInt32 => {}
        opcode::kCheckedHoleyFloat64ToInt32 => {}
        opcode::kCheckedHoleyFloat64ToUint32 => {}
        opcode::kCheckedHoleyFloat64ToFloat64 => {}
        opcode::kCheckedInt32ToUint32 => {}
        opcode::kCheckedIntPtrToInt32 => {}
        opcode::kCheckedIntPtrToUint32 => {}
        opcode::kCheckedObjectToIndex => {}
        opcode::kCheckedNumberToInt32 => {}
        opcode::kCheckedNumberToFloat64 => {}
        opcode::kCheckedSmiSizedInt32 => {}
        opcode::kCheckedSmiTagFloat64 => {}
        opcode::kCheckedSmiTagHoleyFloat64 => {}
        opcode::kCheckedSmiTagInt32 => {}
        opcode::kCheckedSmiTagIntPtr => {}
        opcode::kCheckedSmiTagUint32 => {}
        opcode::kCheckedSmiUntag => {}
        opcode::kCheckedUint32ToInt32 => {}
        opcode::kFloat64ToTagged => {}
        opcode::kHoleyFloat64ToTagged => {}
        opcode::kInt32ToNumber => {}
        opcode::kIntPtrToNumber => {}
        opcode::kUint32ToNumber => {}
        opcode::kUnsafeFloat64ToInt32 => {}
        opcode::kUnsafeHoleyFloat64ToInt32 => {}
        opcode::kUnsafeInt32ToUint32 => {}
        opcode::kUnsafeNumberToFloat64 => {}
        opcode::kUnsafeSmiTagInt32 => {}
        opcode::kUnsafeSmiTagFloat64 => {}
        opcode::kUnsafeSmiTagHoleyFloat64 => {}
        opcode::kUnsafeSmiTagIntPtr => {}
        opcode::kUnsafeSmiTagUint32 => {}
        opcode::kUnsafeSmiUntag => {}
        opcode::kInt32BitwiseAnd => {}
        opcode::kInt32BitwiseOr => {}
        opcode::kInt32BitwiseXor => {}
        opcode::kInt32ShiftLeft => {}
        opcode::kInt32ShiftRight => {}
        opcode::kInt32ShiftRightLogical => {}
        opcode::kInt32AbsWithOverflow => {}
        opcode::kInt32Add => {}
        opcode::kInt32Subtract => {}
        opcode::kInt32Multiply => {}
        opcode::kInt32MultiplyOverflownBits => {}
        opcode::kInt32Divide => {}
        opcode::kInt32Increment => {}
        opcode::kInt32Decrement => {}
        opcode::kInt32AddWithOverflow => {}
        opcode::kInt32SubtractWithOverflow => {}
        opcode::kInt32MultiplyWithOverflow => {}
        opcode::kInt32DivideWithOverflow => {}
        opcode::kInt32ModulusWithOverflow => {}
        opcode::kInt32BitwiseNot => {}
        opcode::kInt32NegateWithOverflow => {}
        opcode::kInt32IncrementWithOverflow => {}
        opcode::kInt32DecrementWithOverflow => {}
        opcode::kInt32Compare => {}
        opcode::kInt32ToBoolean => {}
        opcode::kFloat64Abs => {}
        opcode::kFloat64Add => {}
        opcode::kFloat64SpeculateSafeAdd => {}
        opcode::kFloat64Subtract => {}
        opcode::kFloat64Multiply => {}
        opcode::kFloat64Divide => {}
        opcode::kFloat64Exponentiate => {}
        opcode::kFloat64Modulus => {}
        opcode::kFloat64Negate => {}
        opcode::kFloat64Max => {}
        opcode::kFloat64Min => {}
        opcode::kFloat64RoundToFloat32 => {}
        opcode::kFloat64Round => {}
        opcode::kFloat64Compare => {}
        opcode::kFloat64SameValue => {}
        opcode::kFloat64ToBoolean => {}
        opcode::kFloat64Ieee754Unary => {}
        opcode::kFloat64Ieee754Binary => {}
        opcode::kFloat64Sqrt => {}
        opcode::kCheckedSmiIncrement => {}
        opcode::kCheckedSmiDecrement => {}
        opcode::kGenericAdd => {
            {
                rt::temp!(t_106, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_106.p(), targets);
                PrintLazyDeopt::<GenericAdd>(os, t_106.live(), NodeBase::Cast::<GenericAdd>(node), max_node_id);
            }
            {
                rt::temp!(t_107, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_107.p(), targets);
                PrintExceptionHandlerPoint::<GenericAdd>(
                    os,
                    t_107.live(),
                    NodeBase::Cast::<GenericAdd>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericSubtract => {
            {
                rt::temp!(t_108, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_108.p(), targets);
                PrintLazyDeopt::<GenericSubtract>(
                    os,
                    t_108.live(),
                    NodeBase::Cast::<GenericSubtract>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_109, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_109.p(), targets);
                PrintExceptionHandlerPoint::<GenericSubtract>(
                    os,
                    t_109.live(),
                    NodeBase::Cast::<GenericSubtract>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericMultiply => {
            {
                rt::temp!(t_110, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_110.p(), targets);
                PrintLazyDeopt::<GenericMultiply>(
                    os,
                    t_110.live(),
                    NodeBase::Cast::<GenericMultiply>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_111, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_111.p(), targets);
                PrintExceptionHandlerPoint::<GenericMultiply>(
                    os,
                    t_111.live(),
                    NodeBase::Cast::<GenericMultiply>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericDivide => {
            {
                rt::temp!(t_112, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_112.p(), targets);
                PrintLazyDeopt::<GenericDivide>(os, t_112.live(), NodeBase::Cast::<GenericDivide>(node), max_node_id);
            }
            {
                rt::temp!(t_113, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_113.p(), targets);
                PrintExceptionHandlerPoint::<GenericDivide>(
                    os,
                    t_113.live(),
                    NodeBase::Cast::<GenericDivide>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericModulus => {
            {
                rt::temp!(t_114, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_114.p(), targets);
                PrintLazyDeopt::<GenericModulus>(os, t_114.live(), NodeBase::Cast::<GenericModulus>(node), max_node_id);
            }
            {
                rt::temp!(t_115, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_115.p(), targets);
                PrintExceptionHandlerPoint::<GenericModulus>(
                    os,
                    t_115.live(),
                    NodeBase::Cast::<GenericModulus>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericExponentiate => {
            {
                rt::temp!(t_116, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_116.p(), targets);
                PrintLazyDeopt::<GenericExponentiate>(
                    os,
                    t_116.live(),
                    NodeBase::Cast::<GenericExponentiate>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_117, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_117.p(), targets);
                PrintExceptionHandlerPoint::<GenericExponentiate>(
                    os,
                    t_117.live(),
                    NodeBase::Cast::<GenericExponentiate>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericBitwiseAnd => {
            {
                rt::temp!(t_118, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_118.p(), targets);
                PrintLazyDeopt::<GenericBitwiseAnd>(
                    os,
                    t_118.live(),
                    NodeBase::Cast::<GenericBitwiseAnd>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_119, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_119.p(), targets);
                PrintExceptionHandlerPoint::<GenericBitwiseAnd>(
                    os,
                    t_119.live(),
                    NodeBase::Cast::<GenericBitwiseAnd>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericBitwiseOr => {
            {
                rt::temp!(t_120, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_120.p(), targets);
                PrintLazyDeopt::<GenericBitwiseOr>(
                    os,
                    t_120.live(),
                    NodeBase::Cast::<GenericBitwiseOr>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_121, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_121.p(), targets);
                PrintExceptionHandlerPoint::<GenericBitwiseOr>(
                    os,
                    t_121.live(),
                    NodeBase::Cast::<GenericBitwiseOr>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericBitwiseXor => {
            {
                rt::temp!(t_122, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_122.p(), targets);
                PrintLazyDeopt::<GenericBitwiseXor>(
                    os,
                    t_122.live(),
                    NodeBase::Cast::<GenericBitwiseXor>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_123, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_123.p(), targets);
                PrintExceptionHandlerPoint::<GenericBitwiseXor>(
                    os,
                    t_123.live(),
                    NodeBase::Cast::<GenericBitwiseXor>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericShiftLeft => {
            {
                rt::temp!(t_124, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_124.p(), targets);
                PrintLazyDeopt::<GenericShiftLeft>(
                    os,
                    t_124.live(),
                    NodeBase::Cast::<GenericShiftLeft>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_125, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_125.p(), targets);
                PrintExceptionHandlerPoint::<GenericShiftLeft>(
                    os,
                    t_125.live(),
                    NodeBase::Cast::<GenericShiftLeft>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericShiftRight => {
            {
                rt::temp!(t_126, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_126.p(), targets);
                PrintLazyDeopt::<GenericShiftRight>(
                    os,
                    t_126.live(),
                    NodeBase::Cast::<GenericShiftRight>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_127, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_127.p(), targets);
                PrintExceptionHandlerPoint::<GenericShiftRight>(
                    os,
                    t_127.live(),
                    NodeBase::Cast::<GenericShiftRight>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericShiftRightLogical => {
            {
                rt::temp!(t_128, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_128.p(), targets);
                PrintLazyDeopt::<GenericShiftRightLogical>(
                    os,
                    t_128.live(),
                    NodeBase::Cast::<GenericShiftRightLogical>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_129, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_129.p(), targets);
                PrintExceptionHandlerPoint::<GenericShiftRightLogical>(
                    os,
                    t_129.live(),
                    NodeBase::Cast::<GenericShiftRightLogical>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericBitwiseNot => {
            {
                rt::temp!(t_130, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_130.p(), targets);
                PrintLazyDeopt::<GenericBitwiseNot>(
                    os,
                    t_130.live(),
                    NodeBase::Cast::<GenericBitwiseNot>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_131, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_131.p(), targets);
                PrintExceptionHandlerPoint::<GenericBitwiseNot>(
                    os,
                    t_131.live(),
                    NodeBase::Cast::<GenericBitwiseNot>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericNegate => {
            {
                rt::temp!(t_132, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_132.p(), targets);
                PrintLazyDeopt::<GenericNegate>(os, t_132.live(), NodeBase::Cast::<GenericNegate>(node), max_node_id);
            }
            {
                rt::temp!(t_133, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_133.p(), targets);
                PrintExceptionHandlerPoint::<GenericNegate>(
                    os,
                    t_133.live(),
                    NodeBase::Cast::<GenericNegate>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericIncrement => {
            {
                rt::temp!(t_134, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_134.p(), targets);
                PrintLazyDeopt::<GenericIncrement>(
                    os,
                    t_134.live(),
                    NodeBase::Cast::<GenericIncrement>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_135, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_135.p(), targets);
                PrintExceptionHandlerPoint::<GenericIncrement>(
                    os,
                    t_135.live(),
                    NodeBase::Cast::<GenericIncrement>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericDecrement => {
            {
                rt::temp!(t_136, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_136.p(), targets);
                PrintLazyDeopt::<GenericDecrement>(
                    os,
                    t_136.live(),
                    NodeBase::Cast::<GenericDecrement>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_137, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_137.p(), targets);
                PrintExceptionHandlerPoint::<GenericDecrement>(
                    os,
                    t_137.live(),
                    NodeBase::Cast::<GenericDecrement>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericEqual => {
            {
                rt::temp!(t_138, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_138.p(), targets);
                PrintLazyDeopt::<GenericEqual>(os, t_138.live(), NodeBase::Cast::<GenericEqual>(node), max_node_id);
            }
            {
                rt::temp!(t_139, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_139.p(), targets);
                PrintExceptionHandlerPoint::<GenericEqual>(
                    os,
                    t_139.live(),
                    NodeBase::Cast::<GenericEqual>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericStrictEqual => {
            {
                rt::temp!(t_140, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_140.p(), targets);
                PrintLazyDeopt::<GenericStrictEqual>(
                    os,
                    t_140.live(),
                    NodeBase::Cast::<GenericStrictEqual>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_141, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_141.p(), targets);
                PrintExceptionHandlerPoint::<GenericStrictEqual>(
                    os,
                    t_141.live(),
                    NodeBase::Cast::<GenericStrictEqual>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericLessThan => {
            {
                rt::temp!(t_142, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_142.p(), targets);
                PrintLazyDeopt::<GenericLessThan>(
                    os,
                    t_142.live(),
                    NodeBase::Cast::<GenericLessThan>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_143, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_143.p(), targets);
                PrintExceptionHandlerPoint::<GenericLessThan>(
                    os,
                    t_143.live(),
                    NodeBase::Cast::<GenericLessThan>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericLessThanOrEqual => {
            {
                rt::temp!(t_144, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_144.p(), targets);
                PrintLazyDeopt::<GenericLessThanOrEqual>(
                    os,
                    t_144.live(),
                    NodeBase::Cast::<GenericLessThanOrEqual>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_145, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_145.p(), targets);
                PrintExceptionHandlerPoint::<GenericLessThanOrEqual>(
                    os,
                    t_145.live(),
                    NodeBase::Cast::<GenericLessThanOrEqual>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericGreaterThan => {
            {
                rt::temp!(t_146, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_146.p(), targets);
                PrintLazyDeopt::<GenericGreaterThan>(
                    os,
                    t_146.live(),
                    NodeBase::Cast::<GenericGreaterThan>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_147, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_147.p(), targets);
                PrintExceptionHandlerPoint::<GenericGreaterThan>(
                    os,
                    t_147.live(),
                    NodeBase::Cast::<GenericGreaterThan>(node),
                    max_node_id,
                );
            }
        }
        opcode::kGenericGreaterThanOrEqual => {
            {
                rt::temp!(t_148, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_148.p(), targets);
                PrintLazyDeopt::<GenericGreaterThanOrEqual>(
                    os,
                    t_148.live(),
                    NodeBase::Cast::<GenericGreaterThanOrEqual>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t_149, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_149.p(), targets);
                PrintExceptionHandlerPoint::<GenericGreaterThanOrEqual>(
                    os,
                    t_149.live(),
                    NodeBase::Cast::<GenericGreaterThanOrEqual>(node),
                    max_node_id,
                );
            }
        }
        opcode::kBigIntBinaryOperation => {
            rt::temp!(t_150, __Cr_vector_BasicBlock_ptr_65289);
            __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_150.p(), targets);
            PrintLazyDeopt::<BigIntBinaryOperation>(
                os,
                t_150.live(),
                NodeBase::Cast::<BigIntBinaryOperation>(node),
                max_node_id,
            );
        }
        opcode::kBigIntCompare => {}
        opcode::kBigIntNegate => {}
        opcode::kBuiltinStringFromCharCode => {}
        opcode::kBuiltinStringPrototypeCharCodeOrCodePointAt => {}
        opcode::kCreateFastArrayElements => {}
        opcode::kNewConsString => {}
        opcode::kMapPrototypeGet => {}
        opcode::kMapPrototypeGetInt32Key => {}
        opcode::kSetPrototypeHas => {}
        opcode::kWeakMapPrototypeGet => {}
        opcode::kObjectIsArray => {
            {
                rt::temp!(t_151, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_151.p(), targets);
                PrintLazyDeopt::<ObjectIsArray>(os, t_151.live(), NodeBase::Cast::<ObjectIsArray>(node), max_node_id);
            }
            {
                rt::temp!(t_152, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_152.p(), targets);
                PrintExceptionHandlerPoint::<ObjectIsArray>(
                    os,
                    t_152.live(),
                    NodeBase::Cast::<ObjectIsArray>(node),
                    max_node_id,
                );
            }
        }
        opcode::kProcessWasmArgument => {}
        opcode::kAbort => {}
        opcode::kReturn => {}
        opcode::kDeopt => {}
        opcode::kThrow => {
            {
                rt::temp!(t_153, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_153.p(), targets);
                PrintLazyDeopt::<Throw>(os, t_153.live(), NodeBase::Cast::<Throw>(node), max_node_id);
            }
            {
                rt::temp!(t_154, __Cr_vector_BasicBlock_ptr_65289);
                __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_154.p(), targets);
                PrintExceptionHandlerPoint::<Throw>(os, t_154.live(), NodeBase::Cast::<Throw>(node), max_node_id);
            }
        }
        opcode::kSwitch => {}
        opcode::kBranchIfSmi => {}
        opcode::kBranchIfRootConstant => {}
        opcode::kBranchIfToBooleanTrue => {}
        opcode::kBranchIfInt32ToBooleanTrue => {}
        opcode::kBranchIfInt32BitwiseAndNonZero => {}
        opcode::kBranchIfIntPtrToBooleanTrue => {}
        opcode::kBranchIfFloat64ToBooleanTrue => {}
        opcode::kBranchIfHoleyFloat64ToBooleanTrue => {}
        opcode::kBranchIfFloat64IsHole => {}
        opcode::kBranchIfFloat64IsUndefinedOrHole => {}
        opcode::kBranchIfReferenceEqual => {}
        opcode::kBranchIfInt32Compare => {}
        opcode::kBranchIfUint32Compare => {}
        opcode::kBranchIfFloat64Compare => {}
        opcode::kBranchIfUndefinedOrNull => {}
        opcode::kBranchIfUndetectable => {}
        opcode::kBranchIfJSReceiver => {}
        opcode::kBranchIfTypedArrayBounds => {}
        opcode::kJump => {}
        opcode::kCheckpointedJump => {}
        opcode::kJumpLoop => {}
        _ => {}
    }
}

pub unsafe fn MaybePrintProvenance(
    os: *mut ostream,
    targets: *mut __Cr_vector_BasicBlock_ptr_65289,
    provenance: MaglevGraphLabeller_Provenance,
    existing_provenance: MaglevGraphLabeller_Provenance,
) {
    if !(*v8_flags.p()).maglev_print_provenance.to_bool() {
        return;
    }
    let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    // Print function every time the compilation unit changes.
    let mut needs_function_print = provenance.unit != existing_provenance.unit;
    let mut script = <internal_Tagged_c3d49<Script>>::new();
    let mut position_info = Script_PositionInfo::new();
    let mut has_position_info = false;
    // Print position inside function every time either the position or the
    // compilation unit changes.
    if provenance.position.IsKnown()
        && (op_ne(provenance.position, existing_provenance.position) || provenance.unit != existing_provenance.unit)
    {
        script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(
                SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(provenance.unit))
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // TODO(olivf): Make this background thread safe. Script::GetPositionInfo
        // accesses string content without a guard, which is unsafe on background
        // threads.
        let mut skip_position_info = false;
        if !provenance.unit.is_null() {
            let broker = MaglevCompilationUnit::broker(provenance.unit);
            if !broker.is_null() {
                let local_isolate = JSHeapBroker::local_isolate(broker);
                if !local_isolate.is_null() && !LocalIsolate::is_main_thread(local_isolate) {
                    skip_position_info = true;
                }
            }
        }
        if !skip_position_info {
            has_position_info = Script::GetPositionInfo(
                script.op_arrow(),
                provenance.position.ScriptOffset(),
                &raw mut position_info,
                script_offset_flag::kWithOffset,
            );
        }
        needs_function_print = true;
    }
    // Do the actual function + position print.
    if needs_function_print {
        if script.base.is_null() {
            script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(
                    SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(provenance.unit))
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            );
        }
        {
            rt::temp!(t_1, set_usize);
            rt::temp!(t_2, set_BasicBlock_ptr);
            set_usize::ctor(t_1.p());
            PrintVerticalArrows(
                os,
                targets,
                t_1.live(),
                {
                    set_BasicBlock_ptr::ctor(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        if (*v8_flags.p()).log_colour.to_bool() {
            op_shl_char_traits_i8_i8_ptr(os, c"\x1b[1;34m".as_ptr());
        }
        op_shl_Tagged_Object(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Tagged_Object(
                    os,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(provenance.unit))
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                ),
                c" (".as_ptr(),
            ),
            Script::GetNameOrSourceURL(script.op_arrow()),
        );
        if has_position_info {
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c":".as_ptr()), position_info.line),
                    c":".as_ptr(),
                ),
                position_info.column,
            );
        } else if provenance.position.IsKnown() {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"@".as_ptr()), provenance.position.ScriptOffset());
        }
        op_shl_char_traits_i8_i8_ptr(os, c")\n".as_ptr());
        if (*v8_flags.p()).log_colour.to_bool() {
            op_shl_char_traits_i8_i8_ptr(os, c"\x1b[m".as_ptr());
        }
    }
    // Print current bytecode every time the offset or current compilation unit
    // (i.e. bytecode array) changes.
    if !provenance.bytecode_offset.IsNone()
        && (provenance.bytecode_offset.op_ne(existing_provenance.bytecode_offset)
            || provenance.unit != existing_provenance.unit)
    {
        {
            rt::temp!(t_3, set_usize);
            rt::temp!(t_4, set_BasicBlock_ptr);
            set_usize::ctor(t_3.p());
            PrintVerticalArrows(
                os,
                targets,
                t_3.live(),
                {
                    set_BasicBlock_ptr::ctor(t_4.p());
                    t_4.live()
                },
                false,
            );
        }
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor_DisallowGarbageCollection_ref(
            iterator,
            BytecodeArrayRef::object(&MaglevCompilationUnit::bytecode(provenance.unit)),
            provenance.bytecode_offset.ToInt(),
            &raw mut no_gc,
        );
        let _iterator = rt::guard(iterator);
        if (*v8_flags.p()).log_colour.to_bool() {
            op_shl_char_traits_i8_i8_ptr(os, c"\x1b[0;34m".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_i8_char_traits_i8(os, setw(4)), BytecodeArrayIterator::current_offset(iterator)),
            c" : ".as_ptr(),
        );
        BytecodeArrayIterator::PrintCurrentBytecodeTo(iterator, os);
        op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        if (*v8_flags.p()).log_colour.to_bool() {
            op_shl_char_traits_i8_i8_ptr(os, c"\x1b[m".as_ptr());
        }
    }
}

impl MaglevPrintingVisitor {
    pub unsafe fn Process(this: *mut Self, phi: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        if !Self::print_sweepable_dead_phis(this) && maglev_IsDead_T_12105_365db::<Phi>(phi) {
            return process_result::kContinue;
        }
        {
            rt::temp!(t_1, set_usize);
            rt::temp!(t_2, set_BasicBlock_ptr);
            PrintVerticalArrows(
                (*this).os_,
                &raw const (*this).targets_,
                {
                    set_usize::ctor(t_1.p());
                    t_1.live()
                },
                {
                    set_BasicBlock_ptr::ctor(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            PrintPaddedId(
                (*this).os_,
                (*this).max_node_id_,
                Self::has_regalloc_data(this),
                &raw mut (*phi).base.base,
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c" ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                0,
            );
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"φ".as_ptr());
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kTagged => {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᵀ".as_ptr());
            }
            value_representation::kInt32 => {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᴵ".as_ptr());
            }
            value_representation::kUint32 => {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᵁ".as_ptr());
            }
            value_representation::kFloat64 => {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᶠ".as_ptr());
            }
            value_representation::kHoleyFloat64 => {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ʰᶠ".as_ptr());
            }
            value_representation::kIntPtr | value_representation::kRawPtr | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        if NodeBase::input_count(&raw const (*phi).base.base) == 0 {
            {
                let mut t_5 = rt::room!(Register);
                rt::temp!(t_4, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr((*this).os_, c"ₑ ".as_ptr()), {
                    if Phi::owner(phi).is_valid() {
                        Register::ToString(t_4.p(), {
                            t_5 = Phi::owner(phi);
                            &raw const t_5
                        });
                    } else {
                        <basic_string<i8>>::ctor_0(t_4.p(), c"VO".as_ptr(), rt::zeroed!(allocator<i8>));
                    }
                    t_4.live()
                });
            }
        } else {
            {
                let mut t_7 = rt::room!(Register);
                rt::temp!(t_6, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr()), {
                        if Phi::owner(phi).is_valid() {
                            Register::ToString(t_6.p(), {
                                t_7 = Phi::owner(phi);
                                &raw const t_7
                            });
                        } else {
                            <basic_string<i8>>::ctor_0(t_6.p(), c"VO".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t_6.live()
                    }),
                    c" (".as_ptr(),
                );
            }
            // Manually walk Phi inputs to print just the node labels, without
            // input locations (which are shown in the predecessor block's gap
            // moves).
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*phi).base.base) {
                if i > 0 {
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c", ".as_ptr());
                }
                op_shl_PrintNodeLabel_ref(
                    (*this).os_,
                    &PrintNodeLabel::new(&raw const (*NodeBase::input(&raw mut (*phi).base.base, i).node()).base.base),
                );
                i += 1;
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c")".as_ptr());
        }
        if Self::has_regalloc_data(this) {
            let node_info = ValueNode::regalloc_info(phi as *const ValueNode);
            if ValueNode::is_tagged(phi as *const ValueNode)
                && !(*ValueLocation::operand(RegallocValueNodeInfo::result(node_info))).IsUnallocated()
            {
                if ValueNode::decompresses_tagged_result(phi as *const ValueNode) {
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c" (decompressed)".as_ptr());
                } else {
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c" (compressed)".as_ptr());
                }
            }
            op_shl_InstructionOperand_ref(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c" → ".as_ptr()),
                ValueLocation::operand(RegallocValueNodeInfo::result(node_info)),
            );
            if (*ValueLocation::operand(RegallocValueNodeInfo::result(node_info))).IsAllocated()
                && RegallocValueNodeInfo::is_spilled(node_info)
                && InstructionOperand::op_ne(
                    &RegallocValueNodeInfo::spill_slot(node_info).base.base,
                    ValueLocation::operand(RegallocValueNodeInfo::result(node_info)),
                )
            {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstructionOperand_ref(
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c" (spilled: ".as_ptr()),
                        &RegallocValueNodeInfo::spill_slot(node_info).base.base,
                    ),
                    c")".as_ptr(),
                );
            }
            if RegallocValueNodeInfo::has_valid_live_range(node_info) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c", live range: [".as_ptr()),
                                RegallocValueNodeInfo::live_range(node_info).start,
                            ),
                            c"-".as_ptr(),
                        ),
                        RegallocValueNodeInfo::live_range(node_info).end,
                    ),
                    c"]".as_ptr(),
                );
            }
        } else if ValueNode::unused_inputs_were_visited(phi as *const ValueNode) {
            // This node is dead, node sweeper will remove it.
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"🪦".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c", ".as_ptr()),
                    ValueNode::use_count(phi as *const ValueNode),
                ),
                c" uses".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info_),
            MaxIdWidth((*this).max_node_id_, 2),
        );
        process_result::kContinue
    }

    pub unsafe fn Process_NodeBase_ptr(
        this: *mut Self,
        node: *mut NodeBase,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::Is_ControlNode(node) {
            return Self::Process_ControlNode_ptr(this, NodeBase::Cast::<ControlNode>(node), state);
        }
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(node) {
            return Self::Process(this, NodeBase::Cast::<Phi>(node), state);
        }
        if NodeBase::Is_Node(node) {
            return Self::Process_Node_ptr(this, NodeBase::Cast::<Node>(node), state);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Process_Node_ptr(this: *mut Self, node: *mut Node, state: *const ProcessingState) -> ProcessResult {
        let provenance = *MaglevGraphLabeller::GetNodeProvenance(GetCurrentGraphLabeller(), node as *const NodeBase);
        if !provenance.unit.is_null() {
            {
                rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
                MaybePrintProvenance(
                    (*this).os_,
                    {
                        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), &raw const (*this).targets_);
                        t_1.live()
                    },
                    provenance,
                    (*this).existing_provenance_,
                );
            }
            (*this).existing_provenance_ = provenance;
        }
        {
            rt::temp!(t_2, __Cr_vector_BasicBlock_ptr_65289);
            MaybePrintEagerDeopt(
                (*this).os_,
                {
                    __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_2.p(), &raw const (*this).targets_);
                    t_2.live()
                },
                node as *mut NodeBase,
                (*this).max_node_id_ as i32,
            );
        }
        {
            rt::temp!(t_3, set_usize);
            rt::temp!(t_4, set_BasicBlock_ptr);
            PrintVerticalArrows(
                (*this).os_,
                &raw const (*this).targets_,
                {
                    set_usize::ctor(t_3.p());
                    t_3.live()
                },
                {
                    set_BasicBlock_ptr::ctor(t_4.p());
                    t_4.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            PrintPaddedId(
                (*this).os_,
                (*this).max_node_id_,
                Self::has_regalloc_data(this),
                node as *mut NodeBase,
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), c" ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                0,
            );
        }
        if NodeBase::properties(node as *const NodeBase).is_call() {
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"🐢 ".as_ptr());
        }
        let line: i32 = if !(*this).counting_stream_.is_null() {
            LineCountingStream::current_line((*this).counting_stream_)
        } else {
            -1
        };
        op_shl_char_traits_i8_i8_ptr(
            crate::src::maglev::maglev_graph_labeller::op_shl(
                (*this).os_,
                &PrintNode::new(node as *const NodeBase, Self::has_regalloc_data(this), false),
            ),
            c"\n".as_ptr(),
        );
        if !(*this).counting_stream_.is_null() {
            MaglevGraphLabeller::SetNodeLineNumber(GetCurrentGraphLabeller(), node as *const NodeBase, line);
        }
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info_),
            MaxIdWidth((*this).max_node_id_, 2),
        );
        {
            rt::temp!(t_6, __Cr_vector_BasicBlock_ptr_65289);
            MaybePrintLazyDeoptOrExceptionHandler(
                (*this).os_,
                {
                    __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_6.p(), &raw const (*this).targets_);
                    t_6.live()
                },
                node as *mut NodeBase,
                (*this).max_node_id_ as i32,
            );
        }
        process_result::kContinue
    }

    pub unsafe fn Process_ControlNode_ptr(
        this: *mut Self,
        control_node: *mut ControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let provenance =
            *MaglevGraphLabeller::GetNodeProvenance(GetCurrentGraphLabeller(), control_node as *const NodeBase);
        if !provenance.unit.is_null() {
            {
                rt::temp!(t_1, __Cr_vector_BasicBlock_ptr_65289);
                MaybePrintProvenance(
                    (*this).os_,
                    {
                        __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_1.p(), &raw const (*this).targets_);
                        t_1.live()
                    },
                    provenance,
                    (*this).existing_provenance_,
                );
            }
            (*this).existing_provenance_ = provenance;
        }
        {
            rt::temp!(t_2, __Cr_vector_BasicBlock_ptr_65289);
            MaybePrintEagerDeopt(
                (*this).os_,
                {
                    __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_2.p(), &raw const (*this).targets_);
                    t_2.live()
                },
                control_node as *mut NodeBase,
                (*this).max_node_id_ as i32,
            );
        }
        let mut has_fallthrough = false;
        if NodeBase::Is::<{ NodeBase::opcode_of_JumpLoop }>(control_node as *const NodeBase) {
            let target = UnconditionalControlNode::target(
                NodeBase::Cast::<JumpLoop>(control_node as *mut NodeBase) as *const UnconditionalControlNode
            );
            {
                rt::temp!(t_3, set_usize);
                let mut t_5 = rt::room!([*mut BasicBlock; 1]);
                rt::temp!(t_4, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*this).os_,
                    &raw const (*this).targets_,
                    {
                        set_usize::ctor(t_3.p());
                        t_3.live()
                    },
                    {
                        set_BasicBlock_ptr::__Cr_ctor_T_T_e1afd(
                            t_4.p(),
                            initializer_list::<*mut BasicBlock> {
                                __begin_: {
                                    t_5 = [target];
                                    &raw const t_5
                                } as *const *mut BasicBlock,
                                __size_: 1,
                            },
                            rt::zeroed!(__Cr_less_755af<*mut BasicBlock>),
                        );
                        t_4.live()
                    },
                    true,
                );
            }
            op_shl_char_traits_i8_i8_ptr((*this).os_, c"◄─".as_ptr());
            {
                rt::temp!(t_6, basic_string<i8>);
                PrintPaddedId(
                    (*this).os_,
                    (*this).max_node_id_,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::ctor_0(t_6.p(), c"─".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    -2,
                );
            }
            replace_ba9c(
                __Cr_vector_BasicBlock_ptr_65289::begin(&raw mut (*this).targets_),
                __Cr_vector_BasicBlock_ptr_65289::end(&raw mut (*this).targets_),
                &raw const target,
                &std::ptr::null_mut::<BasicBlock>(),
            );
        } else if NodeBase::Is_UnconditionalControlNode(control_node as *const NodeBase) {
            let target = UnconditionalControlNode::target(NodeBase::Cast::<UnconditionalControlNode>(
                control_node as *mut NodeBase,
            ));
            rt::local!(arrows_starting_here, set_usize);
            set_usize::ctor(arrows_starting_here);
            let _arrows_starting_here = rt::guard(arrows_starting_here);
            has_fallthrough |= !AddTargetIfNotNext(
                &raw mut (*this).targets_,
                target,
                ProcessingState::next_block(state),
                arrows_starting_here,
            );
            {
                rt::temp!(t_7, set_usize);
                rt::temp!(t_8, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*this).os_,
                    &raw const (*this).targets_,
                    {
                        set_usize::ctor_set_usize_ref(t_7.p(), arrows_starting_here);
                        t_7.live()
                    },
                    {
                        set_BasicBlock_ptr::ctor(t_8.p());
                        t_8.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t_9, basic_string<i8>);
                PrintPaddedId(
                    (*this).os_,
                    (*this).max_node_id_,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_9.p(),
                            if has_fallthrough { c" ".as_ptr() } else { c"─".as_ptr() },
                            rt::zeroed!(allocator<i8>),
                        );
                        t_9.live()
                    },
                    0,
                );
            }
        } else if NodeBase::Is_BranchControlNode(control_node as *const NodeBase) {
            let true_target =
                BranchControlNode::if_true(NodeBase::Cast::<BranchControlNode>(control_node as *mut NodeBase));
            let false_target =
                BranchControlNode::if_false(NodeBase::Cast::<BranchControlNode>(control_node as *mut NodeBase));
            rt::local!(arrows_starting_here, set_usize);
            set_usize::ctor(arrows_starting_here);
            let _arrows_starting_here_2 = rt::guard(arrows_starting_here);
            has_fallthrough |= !AddTargetIfNotNext(
                &raw mut (*this).targets_,
                false_target,
                ProcessingState::next_block(state),
                arrows_starting_here,
            );
            has_fallthrough |= !AddTargetIfNotNext(
                &raw mut (*this).targets_,
                true_target,
                ProcessingState::next_block(state),
                arrows_starting_here,
            );
            {
                rt::temp!(t_10, set_usize);
                rt::temp!(t_11, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*this).os_,
                    &raw const (*this).targets_,
                    {
                        set_usize::ctor_set_usize_ref(t_10.p(), arrows_starting_here);
                        t_10.live()
                    },
                    {
                        set_BasicBlock_ptr::ctor(t_11.p());
                        t_11.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t_12, basic_string<i8>);
                PrintPaddedId(
                    (*this).os_,
                    (*this).max_node_id_,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::ctor_0(t_12.p(), c"─".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_12.live()
                    },
                    0,
                );
            }
        } else if NodeBase::Is::<{ NodeBase::opcode_of_Switch }>(control_node as *const NodeBase) {
            rt::local!(arrows_starting_here, set_usize);
            set_usize::ctor(arrows_starting_here);
            let _arrows_starting_here_3 = rt::guard(arrows_starting_here);
            let mut i: i32 = 0;
            while i < Switch::size(NodeBase::Cast::<Switch>(control_node as *mut NodeBase)) {
                let target = Switch::targets(NodeBase::Cast::<Switch>(control_node as *mut NodeBase)).offset(i as isize)
                    as *const BasicBlockRef;
                has_fallthrough |= !AddTargetIfNotNext(
                    &raw mut (*this).targets_,
                    BasicBlockRef::block_ptr(target),
                    ProcessingState::next_block(state),
                    arrows_starting_here,
                );
                i += 1;
            }
            if Switch::has_fallthrough(NodeBase::Cast::<Switch>(control_node as *mut NodeBase)) {
                let fallthrough_target = Switch::fallthrough(NodeBase::Cast::<Switch>(control_node as *mut NodeBase));
                has_fallthrough |= !AddTargetIfNotNext(
                    &raw mut (*this).targets_,
                    fallthrough_target,
                    ProcessingState::next_block(state),
                    arrows_starting_here,
                );
            }
            {
                rt::temp!(t_13, set_usize);
                rt::temp!(t_14, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*this).os_,
                    &raw const (*this).targets_,
                    {
                        set_usize::ctor_set_usize_ref(t_13.p(), arrows_starting_here);
                        t_13.live()
                    },
                    {
                        set_BasicBlock_ptr::ctor(t_14.p());
                        t_14.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t_15, basic_string<i8>);
                PrintPaddedId(
                    (*this).os_,
                    (*this).max_node_id_,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::ctor_0(t_15.p(), c"─".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    },
                    0,
                );
            }
        } else {
            {
                rt::temp!(t_16, set_usize);
                rt::temp!(t_17, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*this).os_,
                    &raw const (*this).targets_,
                    {
                        set_usize::ctor(t_16.p());
                        t_16.live()
                    },
                    {
                        set_BasicBlock_ptr::ctor(t_17.p());
                        t_17.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t_18, basic_string<i8>);
                PrintPaddedId(
                    (*this).os_,
                    (*this).max_node_id_,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::ctor_0(t_18.p(), c" ".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_18.live()
                    },
                    0,
                );
            }
        }
        let line: i32 = if !(*this).counting_stream_.is_null() {
            LineCountingStream::current_line((*this).counting_stream_)
        } else {
            -1
        };
        op_shl_char_traits_i8_i8_ptr(
            crate::src::maglev::maglev_graph_labeller::op_shl(
                (*this).os_,
                &PrintNode::new(control_node as *const NodeBase, Self::has_regalloc_data(this), false),
            ),
            c"\n".as_ptr(),
        );
        if !(*this).counting_stream_.is_null() {
            MaglevGraphLabeller::SetNodeLineNumber(GetCurrentGraphLabeller(), control_node as *const NodeBase, line);
        }
        let mut printed_phis = false;
        if NodeBase::Is_UnconditionalControlNode(control_node as *const NodeBase) {
            let target = UnconditionalControlNode::target(NodeBase::Cast::<UnconditionalControlNode>(
                control_node as *mut NodeBase,
            ));
            if BasicBlock::has_phi(target) {
                printed_phis = true;
                {
                    rt::temp!(t_19, set_usize);
                    rt::temp!(t_20, set_BasicBlock_ptr);
                    PrintVerticalArrows(
                        (*this).os_,
                        &raw const (*this).targets_,
                        {
                            set_usize::ctor(t_19.p());
                            t_19.live()
                        },
                        {
                            set_BasicBlock_ptr::ctor(t_20.p());
                            t_20.live()
                        },
                        false,
                    );
                }
                PrintPadding_u32((*this).os_, (*this).max_node_id_, -1);
                op_shl_char_traits_i8_i8_ptr((*this).os_, if has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() });
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"  with gap moves:\n".as_ptr());
                let mut pid = BasicBlock::predecessor_id(ProcessingState::block(state));
                let range_1 = BasicBlock::phis(target);
                let mut begin_1 = <ThreadedListBase<Phi>>::base_begin_1acd5(range_1);
                let end_1 = <ThreadedListBase<Phi>>::end(range_1);
                while !begin_1.op_eq(end_1) {
                    'next: {
                        let phi = *<ThreadedListBase_Iterator_<Phi>>::op_deref(&raw mut begin_1);
                        if !Self::print_sweepable_dead_phis(this) && maglev_IsDead_T_12105_365db::<Phi>(phi) {
                            break 'next;
                        }
                        {
                            rt::temp!(t_21, set_usize);
                            rt::temp!(t_22, set_BasicBlock_ptr);
                            PrintVerticalArrows(
                                (*this).os_,
                                &raw const (*this).targets_,
                                {
                                    set_usize::ctor(t_21.p());
                                    t_21.live()
                                },
                                {
                                    set_BasicBlock_ptr::ctor(t_22.p());
                                    t_22.live()
                                },
                                false,
                            );
                        }
                        PrintPadding_u32((*this).os_, (*this).max_node_id_, -1);
                        op_shl_char_traits_i8_i8_ptr(
                            (*this).os_,
                            if has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() },
                        );
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c"    - ".as_ptr());
                        MaglevGraphLabeller::PrintInput(
                            GetCurrentGraphLabeller(),
                            (*this).os_,
                            ConstInput::new(NodeBase::input(&raw mut (*phi).base.base, pid)),
                            Self::has_regalloc_data(this),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" → ".as_ptr()),
                                MaglevGraphLabeller::NodeId(GetCurrentGraphLabeller(), &raw const (*phi).base.base),
                            ),
                            c": φ".as_ptr(),
                        );
                        match ValueNode::value_representation(phi as *const ValueNode) {
                            value_representation::kTagged => {
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᵀ".as_ptr());
                            }
                            value_representation::kInt32 => {
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᴵ".as_ptr());
                            }
                            value_representation::kUint32 => {
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᵁ".as_ptr());
                            }
                            value_representation::kFloat64 => {
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ᶠ".as_ptr());
                            }
                            value_representation::kHoleyFloat64 => {
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c"ʰᶠ".as_ptr());
                            }
                            value_representation::kIntPtr
                            | value_representation::kRawPtr
                            | value_representation::kNone => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                        {
                            let mut t_24 = rt::room!(Register);
                            rt::temp!(t_23, basic_string<i8>);
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr()),
                                {
                                    if Phi::owner(phi).is_valid() {
                                        Register::ToString(t_23.p(), {
                                            t_24 = Phi::owner(phi);
                                            &raw const t_24
                                        });
                                    } else {
                                        <basic_string<i8>>::ctor_0(
                                            t_23.p(),
                                            c"VO".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                    }
                                    t_23.live()
                                },
                            );
                        }
                        if Self::has_regalloc_data(this) {
                            op_shl_InstructionOperand_ref(
                                op_shl_char_traits_i8_i8_ptr((*this).os_, c" ".as_ptr()),
                                ValueLocation::operand(Node::result(phi as *mut Node)),
                            );
                        }
                        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
                    }
                    <ThreadedListBase_Iterator_<Phi>>::base_op_inc_d23b0(&raw mut begin_1);
                }
                if MergePointInterpreterFrameState::has_register_state(BasicBlock::state(target)) {
                    {
                        rt::temp!(t_25, set_usize);
                        rt::temp!(t_26, set_BasicBlock_ptr);
                        PrintVerticalArrows(
                            (*this).os_,
                            &raw const (*this).targets_,
                            {
                                set_usize::ctor(t_25.p());
                                t_25.live()
                            },
                            {
                                set_BasicBlock_ptr::ctor(t_26.p());
                                t_26.live()
                            },
                            false,
                        );
                    }
                    PrintPadding_u32((*this).os_, (*this).max_node_id_, -1);
                    op_shl_char_traits_i8_i8_ptr(
                        (*this).os_,
                        if has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() },
                    );
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"  with register merges:\n".as_ptr());
                    let mut print_register_merges = MaglevPrintingVisitor_Process_Lambda {
                        pid: &raw mut pid,
                        this_: this,
                        has_fallthrough: &raw mut has_fallthrough,
                    };
                    MergePointRegisterState::ForEachGeneralRegister_Lambda_ref(
                        MergePointInterpreterFrameState::register_state(BasicBlock::state(target)),
                        &raw mut print_register_merges,
                    );
                    MergePointRegisterState::ForEachDoubleRegister_Lambda_ref(
                        MergePointInterpreterFrameState::register_state(BasicBlock::state(target)),
                        &raw mut print_register_merges,
                    );
                }
            }
        }
        {
            rt::temp!(t_27, __Cr_vector_BasicBlock_ptr_65289);
            MaybePrintLazyDeoptOrExceptionHandler(
                (*this).os_,
                {
                    __Cr_vector_BasicBlock_ptr_65289::__Cr_ctor_T_b7b0f(t_27.p(), &raw const (*this).targets_);
                    t_27.live()
                },
                control_node as *mut NodeBase,
                (*this).max_node_id_ as i32,
            );
        }
        {
            rt::temp!(t_28, set_usize);
            rt::temp!(t_29, set_BasicBlock_ptr);
            PrintVerticalArrows(
                (*this).os_,
                &raw const (*this).targets_,
                {
                    set_usize::ctor(t_28.p());
                    t_28.live()
                },
                {
                    set_BasicBlock_ptr::ctor(t_29.p());
                    t_29.live()
                },
                false,
            );
        }
        if has_fallthrough {
            PrintPadding_u32((*this).os_, (*this).max_node_id_, -1);
            if printed_phis {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"▼".as_ptr());
            } else {
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"↓".as_ptr());
            }
        }
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n".as_ptr());
        // TODO(leszeks): Allow MaglevPrintingVisitorOstream to print the arrowhead
        // so that it overlaps the fallthrough arrow.
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info_),
            MaxIdWidth((*this).max_node_id_, 2),
        );
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitor_Process_Lambda {
    pub pid: *mut i32,
    pub this_: *mut MaglevPrintingVisitor,
    pub has_fallthrough: *mut bool,
}

impl MaglevPrintingVisitor_Process_Lambda {
    #[inline]
    pub unsafe fn call_Register(
        this: *const Self,
        reg: crate::src::codegen::x64::register_x64::Register,
        state: RegisterState,
    ) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        if LoadMergeState_ValueNode_ptr_ptr(state, &raw mut node, &raw mut merge) {
            let source = *RegisterMerge::operand(merge, *(*this).pid as usize);
            {
                rt::temp!(t_1, set_usize);
                rt::temp!(t_2, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*(*this).this_).os_,
                    &raw const (*(*this).this_).targets_,
                    {
                        set_usize::ctor(t_1.p());
                        t_1.live()
                    },
                    {
                        set_BasicBlock_ptr::ctor(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            PrintPadding_u32((*(*this).this_).os_, (*(*this).this_).max_node_id_, -1);
            op_shl_char_traits_i8_i8_ptr(
                (*(*this).this_).os_,
                if *(*this).has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() },
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Register_const_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_InstructionOperand_ref(
                            op_shl_char_traits_i8_i8_ptr((*(*this).this_).os_, c"    - ".as_ptr()),
                            &raw const source,
                        ),
                        c" → ".as_ptr(),
                    ),
                    reg,
                ),
                c"\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn call_XMMRegister(this: *const Self, reg: XMMRegister, state: RegisterState) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        if LoadMergeState_ValueNode_ptr_ptr(state, &raw mut node, &raw mut merge) {
            let source = *RegisterMerge::operand(merge, *(*this).pid as usize);
            {
                rt::temp!(t_1, set_usize);
                rt::temp!(t_2, set_BasicBlock_ptr);
                PrintVerticalArrows(
                    (*(*this).this_).os_,
                    &raw const (*(*this).this_).targets_,
                    {
                        set_usize::ctor(t_1.p());
                        t_1.live()
                    },
                    {
                        set_BasicBlock_ptr::ctor(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            PrintPadding_u32((*(*this).this_).os_, (*(*this).this_).max_node_id_, -1);
            op_shl_char_traits_i8_i8_ptr(
                (*(*this).this_).os_,
                if *(*this).has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() },
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_XMMRegister_const_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_InstructionOperand_ref(
                            op_shl_char_traits_i8_i8_ptr((*(*this).this_).os_, c"    - ".as_ptr()),
                            &raw const source,
                        ),
                        c" → ".as_ptr(),
                    ),
                    reg,
                ),
                c"\n".as_ptr(),
            );
        }
    }
}

pub unsafe fn PrintGraph(os: *mut ostream, graph: *mut Graph, phase: MaglevPhase) {
    rt::local!(counting_stream, LineCountingStream);
    LineCountingStream::ctor(counting_stream, os);
    let _counting_stream = rt::guard(counting_stream);
    rt::local!(printer, GraphProcessor<MaglevPrintingVisitor>);
    GraphProcessor::<MaglevPrintingVisitor>::ctor_61fb(printer, counting_stream, graph, phase);
    let _printer = rt::guard(printer);
    GraphProcessor::<MaglevPrintingVisitor>::maglev_ProcessGraph_Graph_ptr_0559e(printer, graph);
}

pub unsafe fn PrintGraphToFile(graph: *mut Graph, phase: MaglevPhase) {
    rt::local!(func_name, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
        func_name,
        MaglevCompilationInfo::function_name(Graph::compilation_info(graph)),
    );
    let _func_name = rt::guard(func_name);
    let mut filename = rt::room!(basic_string<i8>);
    GetMaglevGraphFilename(
        &raw mut filename,
        func_name,
        MaglevCompilationInfo::optimization_id(Graph::compilation_info(graph)),
    );
    let _filename = rt::guard(&raw mut filename);
    rt::local!(file, ofstream);
    ofstream::ctor_string_ref(file, &raw const filename, ios_base::out);
    let _file = rt::guard(file);
    if ofstream::is_open(file) {
        PrintGraph(file as *mut ostream, graph, phase);
    } else {
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"Warning: Failed to open file ".as_ptr()),
                    &raw const filename,
                ),
                c" for GDB JIT".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        );
    }
}

impl PrintNode {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        NodeBase::Print_ostream_ref((*this).node_, os, (*this).has_regalloc_data_, (*this).skip_targets_);
    }
}

impl PrintNodeLabel {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        MaglevGraphLabeller::PrintNodeLabel(GetCurrentGraphLabeller(), os, (*this).node_, false);
    }
}

impl BasicBlock {
    /// For GDB: Print any basic block with `print bb->Print()`.
    pub unsafe fn Print(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"Block".as_ptr());
        if Self::is_loop(this) {
            if MergePointInterpreterFrameState::is_loop_with_peeled_iteration(Self::state(this)) {
                op_shl_char_traits_i8_i8_ptr(cout.p(), c" (peeled loop)".as_ptr());
            } else if Self::has_state(this) && MergePointInterpreterFrameState::is_resumable_loop(Self::state(this)) {
                op_shl_char_traits_i8_i8_ptr(cout.p(), c" (resumable loop)".as_ptr());
            } else {
                op_shl_char_traits_i8_i8_ptr(cout.p(), c" (loop header)".as_ptr());
            }
        } else if Self::is_exception_handler_block(this) {
            op_shl_char_traits_i8_i8_ptr(cout.p(), c" (exception handler)".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"\n".as_ptr());
        for node in rt::values(
            ZoneVector::<*mut Node>::begin_const(&raw const (*this).nodes_),
            ZoneVector::<*mut Node>::end_const(&raw const (*this).nodes_),
        ) {
            NodeBase::Print(node as *const NodeBase);
        }
        if !(*this).control_node_.is_null() {
            NodeBase::Print((*this).control_node_ as *const NodeBase);
        } else {
            op_shl_char_traits_i8_i8_ptr(cout.p(), c" (missing control node)\n".as_ptr());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitor {
    pub os_: *mut ostream,
    pub counting_stream_: *mut LineCountingStream,
    pub os_for_additional_info_: unique_ptr_ostream,
    pub loop_headers_: set_BasicBlock_ptr,
    pub targets_: __Cr_vector_BasicBlock_ptr_65289,
    pub max_node_id_: u32,
    pub existing_provenance_: MaglevGraphLabeller_Provenance,
    pub phase_: MaglevPhase,
    pub is_maglev_: bool,
}

impl MaglevPrintingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_BasicBlock_ptr_65289::__Cr_dtor_6810b(&raw mut (*this).targets_);
        set_BasicBlock_ptr::__Cr_dtor_573f9(&raw mut (*this).loop_headers_);
        unique_ptr_ostream::__Cr_dtor_efbd6(&raw mut (*this).os_for_additional_info_);
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn os(this: *mut Self) -> *mut ostream { (*this).os_for_additional_info_.op_deref() }

    #[inline]
    pub unsafe fn has_regalloc_data(this: *const Self) -> bool {
        (*this).is_maglev_ && (*this).phase_ as i32 >= kAnyUseMarking as i32
    }

    #[inline]
    pub unsafe fn print_sweepable_dead_phis(this: *const Self) -> bool {
        // The AnyUseMarking processor can keep phis in the graph but remove their
        // backedge, which leads to DCHECK failures when trying to print regalloc
        // data for the removed backedge when displaying phi gap moves. We thus use
        // the avoid printing regalloc data for dead phis' inputs after this phase.
        if !(*this).is_maglev_ {
            // Turbolev never has Maglev regalloc, so no issues there.
            return true;
        }
        // The regalloc data can be incomplete only after AnyUseMarking.
        (*this).phase_ != kAnyUseMarking
    }
}
