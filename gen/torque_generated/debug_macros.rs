// From gen/torque-generated/debug-macros.cc

use crate::include::v8_internal::kHeapObjectTag;
use crate::src::common::globals::int31_t;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::torque::runtime_support::{CastToUnderlyingTypeIfEnum_int31_t, CastToUnderlyingTypeIfEnum_isize};
use crate::tools::debug_helper::copies::lib::tuple::{
    make_tuple_usize_ref_isize_ref_isize_ref, tie_usize_isize_isize, tuple_usize_isize_isize,
    tuple_usize_ref_isize_ref_isize_ref,
};
use crate::tools::debug_helper::debug_helper::{MemoryAccessResult, memory_access_result};
use crate::tools::debug_helper::debug_helper_internal::{EnsureDecompressed, Value_isize, Value_tuple_usize_isize_isize};
use crate::tools::debug_helper::debug_macro_shims::{
    ChangeInt32ToIntPtr, ChangeUint32ToWord, ConstexprIntegerLiteralToIntptr, IntPtrMul, Signed, SmiUntag,
};

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=7&c=3
pub unsafe fn TqDebugFieldSliceFixedArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/contexts.tq?l=12&c=3
pub unsafe fn TqDebugFieldSliceContextElements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as i32 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: usize = EnsureDecompressed(value as usize, p_o);
    if TqDebugConvert_intptr_Smi_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_Smi_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_Smi_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=24&c=3
pub unsafe fn TqDebugFieldSliceWeakFixedArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/arguments.tq?l=32&c=3
pub unsafe fn TqDebugFieldSliceSloppyArgumentsElementsObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x10),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).value;
    if TqDebugNewMutableSlice_Smi_OR_TheHole_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Smi_OR_TheHole_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Smi_OR_TheHole_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=53&c=3
pub unsafe fn TqDebugFieldSliceWeakArrayListObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).value;
    if TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/bytecode-array.tq?l=19&c=3
pub unsafe fn TqDebugFieldSliceBytecodeArrayBytes(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as i32 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: usize = EnsureDecompressed(value as usize, p_o);
    if TqDebugConvert_intptr_Smi_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_Smi_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_Smi_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x28)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x28),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x28)).value;
    if TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/contexts.tq?l=20&c=3
pub unsafe fn TqDebugFieldSliceScriptContextTableObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x10),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).value;
    if TqDebugNewMutableSlice_Context_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Context_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Context_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=7&c=3
pub unsafe fn TqDebugFieldSliceFixedDoubleArrayValues(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_float64_or_undefined_or_hole_0(accessor, p_o, tmp3, tmp2).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_float64_or_undefined_or_hole_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize =
        TqDebugNewMutableSlice_float64_or_undefined_or_hole_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=12&c=3
pub unsafe fn TqDebugFieldSliceByteArrayValues(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/regexp-match-info.tq?l=18&c=3
pub unsafe fn TqDebugFieldSliceRegExpMatchInfoObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x14)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x14),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x14)).value;
    if TqDebugNewMutableSlice_Smi_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Smi_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Smi_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/debug-objects.tq?l=71&c=3
pub unsafe fn TqDebugFieldSliceCoverageInfoSlots(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: i32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<i32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: i32 = value;
    if TqDebugConvert_intptr_int32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_int32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_int32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_CoverageInfoSlot_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_CoverageInfoSlot_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_CoverageInfoSlot_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/descriptor-array.tq?l=38&c=3
pub unsafe fn TqDebugFieldSliceDescriptorArrayEntries(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u16 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u16>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u16 = value;
    if TqDebugConvert_intptr_uint16_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint16_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint16_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x10),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).value;
    if TqDebugNewMutableSlice_DescriptorEntry_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_DescriptorEntry_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_DescriptorEntry_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/feedback-vector.tq?l=31&c=3
pub unsafe fn TqDebugFieldSliceClosureFeedbackCellArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_FeedbackCell_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_FeedbackCell_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_FeedbackCell_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/feedback-vector.tq?l=45&c=36
pub unsafe fn TqDebugFieldSliceFeedbackVectorRawFeedbackSlots(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: i32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<i32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: i32 = value;
    if TqDebugConvert_intptr_int32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_int32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_int32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x1c)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x1c),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x1c)).value;
    if TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=14&c=3
pub unsafe fn TqDebugFieldSliceTrustedFixedArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=19&c=3
pub unsafe fn TqDebugFieldSliceProtectedFixedArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_0(accessor, p_o, tmp3, tmp2).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_0(accessor, p_o, tmp3, tmp2)
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize =
        TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=29&c=3
pub unsafe fn TqDebugFieldSliceWeakHomomorphicFixedArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=34&c=3
pub unsafe fn TqDebugFieldSliceTrustedWeakFixedArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_MaybeObject_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=39&c=3
pub unsafe fn TqDebugFieldSliceProtectedWeakFixedArrayObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_0(accessor, p_o, tmp3, tmp2)
        .validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_0(
                accessor, p_o, tmp3, tmp2,
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize =
        TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=46&c=3
pub unsafe fn TqDebugFieldSliceArrayListObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).value;
    if TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=17&c=3
pub unsafe fn TqDebugFieldSliceTrustedByteArrayValues(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/js-interceptor-map.tq?l=12&c=31
pub unsafe fn TqDebugFieldSliceJSInterceptorMapExtendedPadding(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 2)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 2))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 2)).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x2a)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x2a),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp1: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x2a)).value;
    if TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp2, &raw mut tmp3, &raw mut tmp4),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp2, tmp3, tmp4),
    }
}

// https://crsrc.org/c/v8/src/objects/js-regexp.tq?l=28&c=3
pub unsafe fn TqDebugFieldSliceRegExpDataQuickCheckRejectBitset(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x24)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x24),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp1: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x24)).value;
    if TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp1, tmp0).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp1, tmp0).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp1, tmp0);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp2, &raw mut tmp3, &raw mut tmp4),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp2, tmp3, tmp4),
    }
}

// https://crsrc.org/c/v8/src/objects/literal-objects.tq?l=9&c=3
pub unsafe fn TqDebugFieldSliceObjectBoilerplateDescriptionObjects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x10),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).value;
    if TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/ordered-hash-table.tq?l=22&c=31
pub unsafe fn TqDebugFieldSliceSmallOrderedHashSetPadding(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1)).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 7)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 7))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp1: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 7)).value;
    if TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp2, &raw mut tmp3, &raw mut tmp4),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp2, tmp3, tmp4),
    }
}

// https://crsrc.org/c/v8/src/objects/ordered-hash-table.tq?l=31&c=31
pub unsafe fn TqDebugFieldSliceSmallOrderedHashMapPadding(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1)).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 7)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 7))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp1: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 7)).value;
    if TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp2, &raw mut tmp3, &raw mut tmp4),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp2, tmp3, tmp4),
    }
}

// https://crsrc.org/c/v8/src/objects/ordered-hash-table.tq?l=43&c=31
pub unsafe fn TqDebugFieldSliceSmallOrderedNameDictionaryPadding1(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugConvert_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 1)).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xb)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xb))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp1: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xb)).value;
    if TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint8_0(accessor, p_o, tmp1, tmp0);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp2, &raw mut tmp3, &raw mut tmp4),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp2, tmp3, tmp4),
    }
}

// https://crsrc.org/c/v8/src/objects/prototype-info.tq?l=44&c=3
pub unsafe fn TqDebugFieldSlicePrototypeInfoCachedHandler(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if TqDebugConvert_intptr_constexpr_int31_0(accessor, int31_t::new(PrototypeInfo::kCachedHandlerCount as i32))
        .validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_constexpr_int31_0(
                accessor,
                int31_t::new(PrototypeInfo::kCachedHandlerCount as i32),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize =
        TqDebugConvert_intptr_constexpr_int31_0(accessor, int31_t::new(PrototypeInfo::kCachedHandlerCount as i32))
            .value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x20)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x20),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp1: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x20)).value;
    if TqDebugNewMutableSlice_Zero_OR_LoadHandler_0(accessor, p_o, tmp1, tmp0).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Zero_OR_LoadHandler_0(accessor, p_o, tmp1, tmp0).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize =
        TqDebugNewMutableSlice_Zero_OR_LoadHandler_0(accessor, p_o, tmp1, tmp0);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp2, &raw mut tmp3, &raw mut tmp4),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp2, tmp3, tmp4),
    }
}

// https://crsrc.org/c/v8/src/objects/string.tq?l=141&c=9
pub unsafe fn TqDebugFieldSliceSeqOneByteStringChars(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    let mut value: i32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<i32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: i32 = value;
    if TqDebugConvert_intptr_int32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_int32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_int32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).value;
    if TqDebugNewConstSlice_char8_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewConstSlice_char8_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewConstSlice_char8_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/string.tq?l=147&c=9
pub unsafe fn TqDebugFieldSliceSeqTwoByteStringChars(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    let mut value: i32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<i32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: i32 = value;
    if TqDebugConvert_intptr_int32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_int32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_int32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).value;
    if TqDebugNewConstSlice_char16_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewConstSlice_char16_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewConstSlice_char16_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=35&c=3
pub unsafe fn TqDebugFieldSliceTurboshaftWord32SetTypeElements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=54&c=3
pub unsafe fn TqDebugFieldSliceTurboshaftWord64SetTypeElements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp7: usize = 0;
    let mut tmp8: isize = 0;
    let mut tmp9: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 2)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 2))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 2)).value;
    if IntPtrMul(accessor, tmp2, tmp3).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: IntPtrMul(accessor, tmp2, tmp3).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp4: isize = IntPtrMul(accessor, tmp2, tmp3).value;
    if TqDebugConvert_intptr_intptr_0(accessor, tmp4).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_intptr_0(accessor, tmp4).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp5: isize = TqDebugConvert_intptr_intptr_0(accessor, tmp4).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp6: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 8)).value;
    if TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp6, tmp5).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp6, tmp5).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_uint32_0(accessor, p_o, tmp6, tmp5);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp7, &raw mut tmp8, &raw mut tmp9),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp7, tmp8, tmp9),
    }
}

// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=73&c=3
pub unsafe fn TqDebugFieldSliceTurboshaftFloat64SetTypeElements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: u32 = value;
    if TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_uint32_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_uint32_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc))
                .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0xc)).value;
    if TqDebugNewMutableSlice_float64_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_float64_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_float64_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/wasm/wasm-objects.tq?l=296&c=3
pub unsafe fn TqDebugFieldSliceWasmTypeInfoSupertypes(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_o: usize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(12)).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(12)).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, int31_t::new(12)).value;
    let mut value: u32 = 0;
    let validity: MemoryAccessResult = rt::known(accessor)(
        p_o.wrapping_sub(kHeapObjectTag as usize).wrapping_add(tmp0 as i32 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u32>(),
    );
    if validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize { validity, value: tuple_usize_isize_isize::new_61d7() };
    }
    let tmp1: usize = EnsureDecompressed(value as usize, p_o);
    if TqDebugConvert_intptr_Smi_0(accessor, tmp1).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugConvert_intptr_Smi_0(accessor, tmp1).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp2: isize = TqDebugConvert_intptr_Smi_0(accessor, tmp1).value;
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).validity
        != memory_access_result::kOk
    {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
                accessor,
                IntegerLiteral::new(false, 0x10),
            )
            .validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let tmp3: isize =
        TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, IntegerLiteral::new(false, 0x10)).value;
    if TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity != memory_access_result::kOk {
        return Value_tuple_usize_isize_isize {
            validity: TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2).validity,
            value: tuple_usize_isize_isize::new_61d7(),
        };
    }
    let mut t_2: Value_tuple_usize_isize_isize = TqDebugNewMutableSlice_Object_0(accessor, p_o, tmp3, tmp2);
    let a_1 = &raw mut t_2.value;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp4, &raw mut tmp5, &raw mut tmp6),
        a_1,
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp4, tmp5, tmp6),
    }
}

// https://crsrc.org/c/v8/src/builtins/convert.tq?l=73&c=1
pub unsafe fn TqDebugFromConstexpr_intptr_constexpr_int31_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: int31_t,
) -> Value_isize {
    let tmp0: isize = CastToUnderlyingTypeIfEnum_int31_t(p_i).to_i32() as isize;
    Value_isize { validity: memory_access_result::kOk, value: tmp0 }
}

// https://crsrc.org/c/v8/src/builtins/convert.tq?l=218&c=1
pub unsafe fn TqDebugConvert_intptr_uint32_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: u32,
) -> Value_isize {
    if ChangeUint32ToWord(accessor, p_i).validity != memory_access_result::kOk {
        return Value_isize { validity: ChangeUint32ToWord(accessor, p_i).validity, value: 0 };
    }
    let tmp0: usize = ChangeUint32ToWord(accessor, p_i).value;
    if Signed(accessor, tmp0).validity != memory_access_result::kOk {
        return Value_isize { validity: Signed(accessor, tmp0).validity, value: 0 };
    }
    let tmp1: isize = Signed(accessor, tmp0).value;
    Value_isize { validity: memory_access_result::kOk, value: tmp1 }
}

// https://crsrc.org/c/v8/src/builtins/convert.tq?l=8&c=1
pub unsafe fn TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: IntegerLiteral,
) -> Value_isize {
    if TqDebugFromConstexpr_intptr_constexpr_intptr_0(accessor, ConstexprIntegerLiteralToIntptr(accessor, p_i)).validity
        != memory_access_result::kOk
    {
        return Value_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_intptr_0(
                accessor,
                ConstexprIntegerLiteralToIntptr(accessor, p_i),
            )
            .validity,
            value: 0,
        };
    }
    let tmp0: isize =
        TqDebugFromConstexpr_intptr_constexpr_intptr_0(accessor, ConstexprIntegerLiteralToIntptr(accessor, p_i)).value;
    Value_isize { validity: memory_access_result::kOk, value: tmp0 }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=7&c=3
pub unsafe fn TqDebugNewMutableSlice_Object_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/convert.tq?l=298&c=1
pub unsafe fn TqDebugConvert_intptr_Smi_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_s: usize,
) -> Value_isize {
    if SmiUntag(accessor, p_s).validity != memory_access_result::kOk {
        return Value_isize { validity: SmiUntag(accessor, p_s).validity, value: 0 };
    }
    let tmp0: isize = SmiUntag(accessor, p_s).value as isize;
    Value_isize { validity: memory_access_result::kOk, value: tmp0 }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=24&c=3
pub unsafe fn TqDebugNewMutableSlice_MaybeObject_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/arguments.tq?l=32&c=3
pub unsafe fn TqDebugNewMutableSlice_Smi_OR_TheHole_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/bytecode-array.tq?l=19&c=3
pub unsafe fn TqDebugNewMutableSlice_uint8_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/contexts.tq?l=20&c=3
pub unsafe fn TqDebugNewMutableSlice_Context_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=7&c=3
pub unsafe fn TqDebugNewMutableSlice_float64_or_undefined_or_hole_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/regexp-match-info.tq?l=18&c=3
pub unsafe fn TqDebugNewMutableSlice_Smi_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/convert.tq?l=212&c=1
pub unsafe fn TqDebugConvert_intptr_int32_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: i32,
) -> Value_isize {
    if ChangeInt32ToIntPtr(accessor, p_i).validity != memory_access_result::kOk {
        return Value_isize { validity: ChangeInt32ToIntPtr(accessor, p_i).validity, value: 0 };
    }
    let tmp0: isize = ChangeInt32ToIntPtr(accessor, p_i).value;
    Value_isize { validity: memory_access_result::kOk, value: tmp0 }
}

// https://crsrc.org/c/v8/src/objects/debug-objects.tq?l=71&c=3
pub unsafe fn TqDebugNewMutableSlice_CoverageInfoSlot_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/convert.tq?l=239&c=1
pub unsafe fn TqDebugConvert_intptr_uint16_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_ui: u16,
) -> Value_isize {
    if ChangeUint32ToWord(accessor, p_ui as u32).validity != memory_access_result::kOk {
        return Value_isize { validity: ChangeUint32ToWord(accessor, p_ui as u32).validity, value: 0 };
    }
    let tmp0: usize = ChangeUint32ToWord(accessor, p_ui as u32).value;
    if Signed(accessor, tmp0).validity != memory_access_result::kOk {
        return Value_isize { validity: Signed(accessor, tmp0).validity, value: 0 };
    }
    let tmp1: isize = Signed(accessor, tmp0).value;
    Value_isize { validity: memory_access_result::kOk, value: tmp1 }
}

// https://crsrc.org/c/v8/src/objects/descriptor-array.tq?l=38&c=3
pub unsafe fn TqDebugNewMutableSlice_DescriptorEntry_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/feedback-vector.tq?l=31&c=3
pub unsafe fn TqDebugNewMutableSlice_FeedbackCell_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=19&c=3
pub unsafe fn TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=39&c=3
pub unsafe fn TqDebugNewMutableSlice_ProtectedPointer_Smi_OR_TrustedObject_OR_Weak_TrustedObject_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/base.tq?l=672&c=47
pub unsafe fn TqDebugConvert_intptr_constexpr_IntegerLiteral_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: IntegerLiteral,
) -> Value_isize {
    if TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, p_i).validity != memory_access_result::kOk {
        return Value_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, p_i).validity,
            value: 0,
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_IntegerLiteral_0(accessor, p_i).value;
    Value_isize { validity: memory_access_result::kOk, value: tmp0 }
}

// https://crsrc.org/c/v8/src/objects/js-regexp.tq?l=28&c=3
pub unsafe fn TqDebugNewMutableSlice_uint32_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/torque-internal.tq?l=125&c=23
pub unsafe fn TqDebugConvert_intptr_constexpr_int31_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: int31_t,
) -> Value_isize {
    if TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, p_i).validity != memory_access_result::kOk {
        return Value_isize {
            validity: TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, p_i).validity,
            value: 0,
        };
    }
    let tmp0: isize = TqDebugFromConstexpr_intptr_constexpr_int31_0(accessor, p_i).value;
    Value_isize { validity: memory_access_result::kOk, value: tmp0 }
}

// https://crsrc.org/c/v8/src/objects/prototype-info.tq?l=44&c=3
pub unsafe fn TqDebugNewMutableSlice_Zero_OR_LoadHandler_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/objects/string.tq?l=141&c=9
pub unsafe fn TqDebugNewConstSlice_char8_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/wasm.tq?l=1121&c=26
pub unsafe fn TqDebugNewConstSlice_char16_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/builtins-string.tq?l=217&c=26
pub unsafe fn TqDebugConvert_intptr_intptr_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: isize,
) -> Value_isize {
    Value_isize { validity: memory_access_result::kOk, value: p_i }
}

// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=73&c=3
pub unsafe fn TqDebugNewMutableSlice_float64_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value_tuple_usize_isize_isize {
    let mut tmp0: usize = 0;
    let mut tmp1: isize = 0;
    let mut tmp2: isize = 0;
    tuple_usize_ref_isize_ref_isize_ref::op_assign_usize_isize_isize_0(
        &mut tie_usize_isize_isize(&raw mut tmp0, &raw mut tmp1, &raw mut tmp2),
        &mut make_tuple_usize_ref_isize_ref_isize_ref(p_object, p_offset, p_length),
    );
    Value_tuple_usize_isize_isize {
        validity: memory_access_result::kOk,
        value: make_tuple_usize_ref_isize_ref_isize_ref(tmp0, tmp1, tmp2),
    }
}

// https://crsrc.org/c/v8/src/builtins/convert.tq?l=79&c=1
pub unsafe fn TqDebugFromConstexpr_intptr_constexpr_intptr_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    p_i: isize,
) -> Value_isize {
    let tmp0: isize = CastToUnderlyingTypeIfEnum_isize(p_i);
    Value_isize { validity: memory_access_result::kOk, value: tmp0 }
}
