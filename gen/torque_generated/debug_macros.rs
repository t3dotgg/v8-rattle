// From gen/torque-generated/debug-macros.cc

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::tuple::{make_tuple, tuple};
use crate::src::common::globals::int31_t;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::objects::prototype_info::CachedHandlerIndex;
use crate::src::torque::runtime_support::cast_to_underlying_type_if_enum;
use crate::tools::debug_helper::debug_helper::MemoryAccessResult;
use crate::tools::debug_helper::debug_helper_internal::Value;
use crate::tools::debug_helper::debug_macro_shims::{
    assign_or_return, assign_or_return_2, change_int32_to_int_ptr, change_uint32_to_word,
    constexpr_integer_literal_to_intptr, int_ptr_mul, read_field_or_fail, read_field_or_fail_2,
    read_tagged_field_or_fail, signed, smi_untag,
};

// The following includes are here to provide some constants definitions.

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=7&c=3
pub unsafe fn tq_debug_field_slice_fixed_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/contexts.tq?l=12&c=3
pub unsafe fn tq_debug_field_slice_context_elements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: usize = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_tagged_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as i32 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_smi_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=24&c=3
pub unsafe fn tq_debug_field_slice_weak_fixed_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_maybe_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/arguments.tq?l=32&c=3
pub unsafe fn tq_debug_field_slice_sloppy_arguments_elements_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x10)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_smi_or_the_hole_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=53&c=3
pub unsafe fn tq_debug_field_slice_weak_array_list_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 0xc))
    );
    assign_or_return!(tq_debug_new_mutable_slice_maybe_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/bytecode-array.tq?l=19&c=3
pub unsafe fn tq_debug_field_slice_bytecode_array_bytes(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: usize = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    read_tagged_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as i32 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_smi_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x28)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_uint8_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/contexts.tq?l=20&c=3
pub unsafe fn tq_debug_field_slice_script_context_table_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x10)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_context_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=7&c=3
pub unsafe fn tq_debug_field_slice_fixed_double_array_values(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(
        tq_debug_new_mutable_slice_float64_or_undefined_or_hole_0(accessor, p_o, tmp3, tmp2),
        tmp4,
        tmp5,
        tmp6
    );
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=12&c=3
pub unsafe fn tq_debug_field_slice_byte_array_values(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_uint8_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/regexp-match-info.tq?l=18&c=3
pub unsafe fn tq_debug_field_slice_regexp_match_info_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x14)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_smi_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/debug-objects.tq?l=71&c=3
pub unsafe fn tq_debug_field_slice_coverage_info_slots(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: i32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail_2!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_int32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_coverage_info_slot_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/descriptor-array.tq?l=38&c=3
pub unsafe fn tq_debug_field_slice_descriptor_array_entries(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u16 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    let mut value: u16 = 0;
    let validity = MemoryAccessResult::from_raw(rt::known(accessor)(
        p_o.wrapping_sub(HEAP_OBJECT_TAG as usize).wrapping_add(tmp0 as usize),
        &raw mut value as *mut rt::c_void,
        size_of::<u16>(),
    ));
    if !matches!(validity, MemoryAccessResult::Ok) {
        return Value::<tuple<usize, isize, isize>> {
            validity: validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    tmp1 = value;
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint16_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x10)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_descriptor_entry_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/feedback-vector.tq?l=31&c=3
pub unsafe fn tq_debug_field_slice_closure_feedback_cell_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_feedback_cell_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/feedback-vector.tq?l=45&c=36
pub unsafe fn tq_debug_field_slice_feedback_vector_raw_feedback_slots(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: i32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail_2!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_int32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x1c)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_maybe_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=14&c=3
pub unsafe fn tq_debug_field_slice_trusted_fixed_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=19&c=3
pub unsafe fn tq_debug_field_slice_protected_fixed_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(
        tq_debug_new_mutable_slice_protected_pointer_smi_or_trusted_object_0(accessor, p_o, tmp3, tmp2),
        tmp4,
        tmp5,
        tmp6
    );
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=29&c=3
pub unsafe fn tq_debug_field_slice_weak_homomorphic_fixed_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_maybe_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=34&c=3
pub unsafe fn tq_debug_field_slice_trusted_weak_fixed_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_maybe_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=39&c=3
pub unsafe fn tq_debug_field_slice_protected_weak_fixed_array_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(
        tq_debug_new_mutable_slice_protected_pointer_smi_or_trusted_object_or_weak_trusted_object_0(
            accessor, p_o, tmp3, tmp2
        ),
        tmp4,
        tmp5,
        tmp6
    );
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=46&c=3
pub unsafe fn tq_debug_field_slice_array_list_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 0xc))
    );
    assign_or_return!(tq_debug_new_mutable_slice_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=17&c=3
pub unsafe fn tq_debug_field_slice_trusted_byte_array_values(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_uint8_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/js-interceptor-map.tq?l=12&c=31
pub unsafe fn tq_debug_field_slice_js_interceptor_map_extended_padding(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: isize = 0;
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if !matches!(
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 2)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_convert_intptr_constexpr_integer_literal_0(
                accessor,
                IntegerLiteral::with_negative(false, 2),
            )
            .validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 =
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 2)).value;
    assign_or_return!(
        tmp1,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x2a)
        )
    );
    assign_or_return_2!(tq_debug_new_mutable_slice_uint8_0(accessor, p_o, tmp1, tmp0), tmp2, tmp3, tmp4);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp2, tmp3, tmp4),
    }
}

/// https://crsrc.org/c/v8/src/objects/js-regexp.tq?l=28&c=3
pub unsafe fn tq_debug_field_slice_regexp_data_quick_check_reject_bitset(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: isize = 0;
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if !matches!(
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_convert_intptr_constexpr_integer_literal_0(
                accessor,
                IntegerLiteral::with_negative(false, 8),
            )
            .validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 =
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8)).value;
    assign_or_return!(
        tmp1,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x24)
        )
    );
    assign_or_return_2!(tq_debug_new_mutable_slice_uint32_0(accessor, p_o, tmp1, tmp0), tmp2, tmp3, tmp4);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp2, tmp3, tmp4),
    }
}

/// https://crsrc.org/c/v8/src/objects/literal-objects.tq?l=9&c=3
pub unsafe fn tq_debug_field_slice_object_boilerplate_description_objects(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x10)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/ordered-hash-table.tq?l=22&c=31
pub unsafe fn tq_debug_field_slice_small_ordered_hash_set_padding(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: isize = 0;
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if !matches!(
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 1)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_convert_intptr_constexpr_integer_literal_0(
                accessor,
                IntegerLiteral::with_negative(false, 1),
            )
            .validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 =
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 1)).value;
    assign_or_return!(
        tmp1,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 7))
    );
    assign_or_return_2!(tq_debug_new_mutable_slice_uint8_0(accessor, p_o, tmp1, tmp0), tmp2, tmp3, tmp4);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp2, tmp3, tmp4),
    }
}

/// https://crsrc.org/c/v8/src/objects/ordered-hash-table.tq?l=31&c=31
pub unsafe fn tq_debug_field_slice_small_ordered_hash_map_padding(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: isize = 0;
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if !matches!(
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 1)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_convert_intptr_constexpr_integer_literal_0(
                accessor,
                IntegerLiteral::with_negative(false, 1),
            )
            .validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 =
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 1)).value;
    assign_or_return!(
        tmp1,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 7))
    );
    assign_or_return_2!(tq_debug_new_mutable_slice_uint8_0(accessor, p_o, tmp1, tmp0), tmp2, tmp3, tmp4);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp2, tmp3, tmp4),
    }
}

/// https://crsrc.org/c/v8/src/objects/ordered-hash-table.tq?l=43&c=31
pub unsafe fn tq_debug_field_slice_small_ordered_name_dictionary_padding1(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: isize = 0;
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if !matches!(
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 1)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_convert_intptr_constexpr_integer_literal_0(
                accessor,
                IntegerLiteral::with_negative(false, 1),
            )
            .validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 =
        tq_debug_convert_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 1)).value;
    assign_or_return!(
        tmp1,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 0xb))
    );
    assign_or_return_2!(tq_debug_new_mutable_slice_uint8_0(accessor, p_o, tmp1, tmp0), tmp2, tmp3, tmp4);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp2, tmp3, tmp4),
    }
}

/// https://crsrc.org/c/v8/src/objects/prototype-info.tq?l=44&c=3
pub unsafe fn tq_debug_field_slice_prototype_info_cached_handler(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: isize = 0;
    let mut tmp2: usize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    if !matches!(
        tq_debug_convert_intptr_constexpr_int31_0(
            accessor,
            int31_t::new(CachedHandlerIndex::CachedHandlerCount as i32)
        )
        .validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_convert_intptr_constexpr_int31_0(
                accessor,
                int31_t::new(CachedHandlerIndex::CachedHandlerCount as i32),
            )
            .validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_convert_intptr_constexpr_int31_0(
        accessor,
        int31_t::new(CachedHandlerIndex::CachedHandlerCount as i32),
    )
    .value;
    assign_or_return!(
        tmp1,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x20)
        )
    );
    assign_or_return_2!(tq_debug_new_mutable_slice_zero_or_load_handler_0(accessor, p_o, tmp1, tmp0), tmp2, tmp3, tmp4);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp2, tmp3, tmp4),
    }
}

/// https://crsrc.org/c/v8/src/objects/string.tq?l=141&c=9
pub unsafe fn tq_debug_field_slice_seq_one_byte_string_chars(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: i32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    read_field_or_fail_2!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_int32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 0xc))
    );
    assign_or_return!(tq_debug_new_const_slice_char8_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/string.tq?l=147&c=9
pub unsafe fn tq_debug_field_slice_seq_two_byte_string_chars(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: i32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    read_field_or_fail_2!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_int32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 0xc))
    );
    assign_or_return!(tq_debug_new_const_slice_char16_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=35&c=3
pub unsafe fn tq_debug_field_slice_turboshaft_word32_set_type_elements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    assign_or_return!(tq_debug_new_mutable_slice_uint32_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=54&c=3
pub unsafe fn tq_debug_field_slice_turboshaft_word64_set_type_elements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: isize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    let mut tmp7: usize = 0;
    let mut tmp8: isize = 0;
    let mut tmp9: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(4)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 2))
    );
    assign_or_return!(tmp4, int_ptr_mul(accessor, tmp2, tmp3));
    assign_or_return!(tmp5, tq_debug_convert_intptr_intptr_0(accessor, tmp4));
    assign_or_return!(
        tmp6,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 8))
    );
    if !matches!(tq_debug_new_mutable_slice_uint32_0(accessor, p_o, tmp6, tmp5).validity, MemoryAccessResult::Ok) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_new_mutable_slice_uint32_0(accessor, p_o, tmp6, tmp5).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    (tmp7, tmp8, tmp9) = tq_debug_new_mutable_slice_uint32_0(accessor, p_o, tmp6, tmp5).value.parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp7, tmp8, tmp9),
    }
}

/// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=73&c=3
pub unsafe fn tq_debug_field_slice_turboshaft_float64_set_type_elements(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: u32 = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(8)).value;
    read_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_uint32_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, IntegerLiteral::with_negative(false, 0xc))
    );
    assign_or_return!(tq_debug_new_mutable_slice_float64_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/wasm/wasm-objects.tq?l=296&c=3
pub unsafe fn tq_debug_field_slice_wasm_type_info_supertypes(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_o: usize,
) -> Value<tuple<usize, isize, isize>> {
    let mut tmp1: usize = 0;
    let mut tmp2: isize = 0;
    let mut tmp3: isize = 0;
    let mut tmp4: usize = 0;
    let mut tmp5: isize = 0;
    let mut tmp6: isize = 0;
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(12)).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<tuple<usize, isize, isize>> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(12)).validity,
            value: tuple::<usize, isize, isize>::new_usize(),
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, int31_t::new(12)).value;
    read_tagged_field_or_fail!(value, validity, tmp1, accessor, p_o, tmp0 as i32 as usize);
    assign_or_return!(tmp2, tq_debug_convert_intptr_smi_0(accessor, tmp1));
    assign_or_return!(
        tmp3,
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
            accessor,
            IntegerLiteral::with_negative(false, 0x10)
        )
    );
    assign_or_return!(tq_debug_new_mutable_slice_object_0(accessor, p_o, tmp3, tmp2), tmp4, tmp5, tmp6);
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp4, tmp5, tmp6),
    }
}

/// https://crsrc.org/c/v8/src/builtins/convert.tq?l=73&c=1
pub unsafe fn tq_debug_from_constexpr_intptr_constexpr_int31_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: int31_t,
) -> Value<isize> {
    let tmp0 = cast_to_underlying_type_if_enum::<int31_t>(p_i).to_i32() as isize;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp0 }
}

/// https://crsrc.org/c/v8/src/builtins/convert.tq?l=218&c=1
pub unsafe fn tq_debug_convert_intptr_uint32_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: u32,
) -> Value<isize> {
    let mut tmp1: isize = 0;
    if !matches!(change_uint32_to_word(accessor, p_i).validity, MemoryAccessResult::Ok) {
        return Value::<isize> { validity: change_uint32_to_word(accessor, p_i).validity, value: 0 };
    }
    let tmp0 = change_uint32_to_word(accessor, p_i).value;
    if !matches!(signed(accessor, tmp0).validity, MemoryAccessResult::Ok) {
        return Value::<isize> { validity: signed(accessor, tmp0).validity, value: 0 };
    }
    tmp1 = signed(accessor, tmp0).value;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp1 }
}

/// https://crsrc.org/c/v8/src/builtins/convert.tq?l=8&c=1
pub unsafe fn tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: IntegerLiteral,
) -> Value<isize> {
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_intptr_0(accessor, constexpr_integer_literal_to_intptr(accessor, p_i))
            .validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<isize> {
            validity: tq_debug_from_constexpr_intptr_constexpr_intptr_0(
                accessor,
                constexpr_integer_literal_to_intptr(accessor, p_i),
            )
            .validity,
            value: 0,
        };
    }
    let tmp0 =
        tq_debug_from_constexpr_intptr_constexpr_intptr_0(accessor, constexpr_integer_literal_to_intptr(accessor, p_i))
            .value;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp0 }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=7&c=3
pub unsafe fn tq_debug_new_mutable_slice_object_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/convert.tq?l=298&c=1
pub unsafe fn tq_debug_convert_intptr_smi_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_s: usize,
) -> Value<isize> {
    if !matches!(smi_untag(accessor, p_s).validity, MemoryAccessResult::Ok) {
        return Value::<isize> { validity: smi_untag(accessor, p_s).validity, value: 0 };
    }
    let tmp0 = smi_untag(accessor, p_s).value as isize;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp0 }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=24&c=3
pub unsafe fn tq_debug_new_mutable_slice_maybe_object_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/arguments.tq?l=32&c=3
pub unsafe fn tq_debug_new_mutable_slice_smi_or_the_hole_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/bytecode-array.tq?l=19&c=3
pub unsafe fn tq_debug_new_mutable_slice_uint8_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/contexts.tq?l=20&c=3
pub unsafe fn tq_debug_new_mutable_slice_context_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-primitive-array.tq?l=7&c=3
pub unsafe fn tq_debug_new_mutable_slice_float64_or_undefined_or_hole_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/regexp-match-info.tq?l=18&c=3
pub unsafe fn tq_debug_new_mutable_slice_smi_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/convert.tq?l=212&c=1
pub unsafe fn tq_debug_convert_intptr_int32_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: i32,
) -> Value<isize> {
    if !matches!(change_int32_to_int_ptr(accessor, p_i).validity, MemoryAccessResult::Ok) {
        return Value::<isize> { validity: change_int32_to_int_ptr(accessor, p_i).validity, value: 0 };
    }
    let tmp0 = change_int32_to_int_ptr(accessor, p_i).value;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp0 }
}

/// https://crsrc.org/c/v8/src/objects/debug-objects.tq?l=71&c=3
pub unsafe fn tq_debug_new_mutable_slice_coverage_info_slot_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/convert.tq?l=239&c=1
pub unsafe fn tq_debug_convert_intptr_uint16_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_ui: u16,
) -> Value<isize> {
    let mut tmp1: isize = 0;
    if !matches!(change_uint32_to_word(accessor, p_ui as u32).validity, MemoryAccessResult::Ok) {
        return Value::<isize> { validity: change_uint32_to_word(accessor, p_ui as u32).validity, value: 0 };
    }
    let tmp0 = change_uint32_to_word(accessor, p_ui as u32).value;
    if !matches!(signed(accessor, tmp0).validity, MemoryAccessResult::Ok) {
        return Value::<isize> { validity: signed(accessor, tmp0).validity, value: 0 };
    }
    tmp1 = signed(accessor, tmp0).value;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp1 }
}

/// https://crsrc.org/c/v8/src/objects/descriptor-array.tq?l=38&c=3
pub unsafe fn tq_debug_new_mutable_slice_descriptor_entry_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/feedback-vector.tq?l=31&c=3
pub unsafe fn tq_debug_new_mutable_slice_feedback_cell_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=19&c=3
pub unsafe fn tq_debug_new_mutable_slice_protected_pointer_smi_or_trusted_object_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/fixed-array.tq?l=39&c=3
pub unsafe fn tq_debug_new_mutable_slice_protected_pointer_smi_or_trusted_object_or_weak_trusted_object_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/base.tq?l=672&c=47
pub unsafe fn tq_debug_convert_intptr_constexpr_integer_literal_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: IntegerLiteral,
) -> Value<isize> {
    if !matches!(
        tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, p_i).validity,
        MemoryAccessResult::Ok
    ) {
        return Value::<isize> {
            validity: tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, p_i).validity,
            value: 0,
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_integer_literal_0(accessor, p_i).value;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp0 }
}

/// https://crsrc.org/c/v8/src/objects/js-regexp.tq?l=28&c=3
pub unsafe fn tq_debug_new_mutable_slice_uint32_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/torque-internal.tq?l=125&c=23
pub unsafe fn tq_debug_convert_intptr_constexpr_int31_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: int31_t,
) -> Value<isize> {
    if !matches!(tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, p_i).validity, MemoryAccessResult::Ok) {
        return Value::<isize> {
            validity: tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, p_i).validity,
            value: 0,
        };
    }
    let tmp0 = tq_debug_from_constexpr_intptr_constexpr_int31_0(accessor, p_i).value;
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp0 }
}

/// https://crsrc.org/c/v8/src/objects/prototype-info.tq?l=44&c=3
pub unsafe fn tq_debug_new_mutable_slice_zero_or_load_handler_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/objects/string.tq?l=141&c=9
pub unsafe fn tq_debug_new_const_slice_char8_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/wasm.tq?l=1121&c=26
pub unsafe fn tq_debug_new_const_slice_char16_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/builtins-string.tq?l=217&c=26
pub unsafe fn tq_debug_convert_intptr_intptr_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: isize,
) -> Value<isize> {
    Value::<isize> { validity: MemoryAccessResult::Ok, value: p_i }
}

/// https://crsrc.org/c/v8/src/objects/turboshaft-types.tq?l=73&c=3
pub unsafe fn tq_debug_new_mutable_slice_float64_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_object: usize,
    p_offset: isize,
    p_length: isize,
) -> Value<tuple<usize, isize, isize>> {
    let (tmp0, tmp1, tmp2) = make_tuple::<usize, isize, isize>(p_object, p_offset, p_length).parts();
    Value::<tuple<usize, isize, isize>> {
        validity: MemoryAccessResult::Ok,
        value: make_tuple::<usize, isize, isize>(tmp0, tmp1, tmp2),
    }
}

/// https://crsrc.org/c/v8/src/builtins/convert.tq?l=79&c=1
pub unsafe fn tq_debug_from_constexpr_intptr_constexpr_intptr_0(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    p_i: isize,
) -> Value<isize> {
    let tmp0 = cast_to_underlying_type_if_enum::<isize>(p_i);
    Value::<isize> { validity: MemoryAccessResult::Ok, value: tmp0 }
}
