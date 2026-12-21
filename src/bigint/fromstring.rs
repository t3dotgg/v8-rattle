// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/fromstring.cc

use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, FROM_STRING_LARGE_THRESHOLD, FromStringAccumulator, Processor, RWDigits, Status, add,
    bit_length, compare, digit_add2, digit_mul, multiply_single,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, Storage};
use crate::src::bigint::util::is_power_of_two;
use crate::src::bigint::vector_arithmetic::add_and_return_overflow;
use rt::{Place as _, Ptr, Text as _};

impl ProcessorImpl {
    /// The classic algorithm: for every part, multiply the accumulator with
    /// the appropriate multiplier, and add the part. O(n²) overall.
    pub unsafe fn from_string_classic(&self, z: RWDigits, accumulator: Ptr<FromStringAccumulator>) {
        // We always have at least one part to process.
        Ptr::to(&mut z.index(0)).assign(accumulator.stack_parts[0]);
        let already_set = RWDigits::with_src(z, 0, 1);
        let mut i: u32 = 1;
        while i < z.len() {
            Ptr::to(&mut z.index(i)).assign(0);
            i += 1;
        }
        // The {FromStringAccumulator} uses stack-allocated storage for the first
        // few parts; if heap storage is used at all then all parts are copied there.
        let num_stack_parts = accumulator.stack_parts_used;
        if num_stack_parts == 1 {
            return;
        }
        let heap_parts = accumulator.heap_parts.p();
        let num_heap_parts = heap_parts.size() as u32;
        // All multipliers are the same, except possibly for the last.
        let max_multiplier = accumulator.max_multiplier;
        if num_heap_parts == 0 {
            for i in 1..num_stack_parts.wrapping_sub(1) {
                multiply_single(z, already_set.base, max_multiplier);
                add(z, *accumulator.stack_parts.p().cast::<usize>().offset(i as isize));
                already_set.set_len(already_set.len().wrapping_add(1));
            }
            multiply_single(z, already_set.base, accumulator.last_multiplier);
            add(z, *accumulator.stack_parts.p().cast::<usize>().offset(num_stack_parts.wrapping_sub(1) as isize));
            return;
        }
        // Parts are stored on the heap.
        for i in 1..num_heap_parts - 1 {
            multiply_single(z, already_set.base, max_multiplier);
            add(z, accumulator.heap_parts.index(i as usize));
            already_set.set_len(already_set.len().wrapping_add(1));
        }
        multiply_single(z, already_set.base, accumulator.last_multiplier);
        add(z, accumulator.heap_parts.back());
    }

    /// The fast algorithm: combine parts in a balanced-binary-tree like order:
    /// Multiply-and-add neighboring pairs of parts, then loop, until only one
    /// part is left. The benefit is that the multiplications will have inputs of
    /// similar sizes, which makes them amenable to fast multiplication algorithms.
    /// We have to do more multiplications than the classic algorithm though,
    /// because we also have to multiply the multipliers.
    /// Optimizations:
    /// - We can skip the multiplier for the first part, because we never need it.
    /// - Most multipliers are the same; we can avoid repeated multiplications and
    ///   just copy the previous result. (In theory we could even de-dupe them, but
    ///   as the parts/multipliers grow, we'll need most of the memory anyway.)
    ///   Copied results are marked with a * below.
    /// - We can reuse memory using a system of three buffers whose usage rotates:
    ///   - one is considered empty, and is overwritten with the new parts,
    ///   - one holds the multipliers (and will be "empty" in the next round), and
    ///   - one initially holds the parts and is overwritten with the new multipliers
    ///   Parts and multipliers both grow in each iteration, and get fewer, so we
    ///   use the space of two adjacent old chunks for one new chunk.
    ///   Since the {heap_parts} vector has the right size, we can use that memory.
    ///   {Z} is also big enough, but it's convenient to let only the last round
    ///   write into it, so the result always ends up in the right place without
    ///   needing another copy. So we need to allocate two scratch vectors.
    /// - We don't have to keep track of the positions and sizes of the chunks,
    ///   because we can deduce their precise placement from the iteration index.
    ///
    /// Example, assuming digit_t is 4 bits, fitting one decimal digit:
    /// Initial state:
    /// parts:        1  2  3  4  5  6  7  8  9  0  1  2  3  4  5
    /// multipliers: 10 10 10 10 10 10 10 10 10 10 10 10 10 10 10
    /// After the first iteration of the outer loop:
    /// parts:         12    34    56    78    90    12    34    5
    /// multipliers:        100  *100  *100  *100  *100  *100   10
    /// After the second iteration:
    /// parts:         1234        5678        9012        345
    /// multipliers:              10000      *10000       1000
    /// After the third iteration:
    /// parts:         12345678                9012345
    /// multipliers:                          10000000
    /// And then there's an obvious last iteration.
    pub unsafe fn from_string_large(&self, mut z: RWDigits, accumulator: Ptr<FromStringAccumulator>) {
        let mut num_parts = accumulator.heap_parts.size() as u32;
        let mut parts = RWDigits::new(accumulator.heap_parts.data(), num_parts);
        rt::scoped!(Storage, temp_storage = Storage::new(num_parts.wrapping_mul(2), self.platform()));
        let mut multipliers = RWDigits::new(temp_storage.get(), num_parts);
        let mut temp = RWDigits::new(temp_storage.get().offset(num_parts as isize), num_parts);
        // Unrolled and specialized first iteration: part_len == 1, so instead of
        // Digits sub-vectors we have individual digit_t values, and the multipliers
        // are known up front.
        let max_multiplier = accumulator.max_multiplier;
        let last_multiplier = accumulator.last_multiplier;
        let new_parts = temp;
        let new_multipliers = parts;
        let mut i: u32 = 0;
        while i.wrapping_add(1) < num_parts {
            let p_in = Ptr::to(&mut parts.index(i)).to_usize();
            let p_in2 = Ptr::to(&mut parts.index(i.wrapping_add(1))).to_usize();
            let m_in = max_multiplier;
            let m_in2: usize = if i == num_parts.wrapping_sub(2) { last_multiplier } else { max_multiplier };
            // p[j] = p[i] * m[i+1] + p[i+1]
            let mut p_high: usize = 0;
            let p_low = digit_mul(p_in, m_in2, p_high.p());
            let mut carry: usize = 0;
            let a = digit_add2(p_low, p_in2, carry.p());
            Ptr::to(&mut new_parts.index(i)).assign(a);
            Ptr::to(&mut new_parts.index(i.wrapping_add(1))).assign(p_high.wrapping_add(carry));
            // m[j] = m[i] * m[i+1]
            if i > 0 {
                if i > 2 && m_in2 != last_multiplier {
                    Ptr::to(&mut new_multipliers.index(i))
                        .assign_writable_digit_reference(new_multipliers.index(i - 2));
                    Ptr::to(&mut new_multipliers.index(i.wrapping_add(1)))
                        .assign_writable_digit_reference(new_multipliers.index(i - 1));
                } else {
                    let mut m_high: usize = 0;
                    let a_2 = digit_mul(m_in, m_in2, m_high.p());
                    Ptr::to(&mut new_multipliers.index(i)).assign(a_2);
                    Ptr::to(&mut new_multipliers.index(i.wrapping_add(1))).assign(m_high);
                }
            }
            i = i.wrapping_add(2);
        }
        // Trailing last part (if {num_parts} was odd).
        if i < num_parts {
            Ptr::to(&mut new_parts.index(i)).assign_writable_digit_reference(parts.index(i));
            Ptr::to(&mut new_multipliers.index(i)).assign(last_multiplier);
            i = i.wrapping_add(2);
        }
        num_parts = i >> 1;
        let new_temp = multipliers;
        parts = new_parts;
        multipliers = new_multipliers;
        temp = new_temp;
        self.add_work_estimate(num_parts as usize);
        let mut part_len: u32 = 2;
        // Remaining iterations.
        while num_parts > 1 {
            // In the very last iteration, write into {Z}.
            let new_parts = *if num_parts == 2 { z.p() } else { temp.p() };
            let new_multipliers = parts;
            let new_part_len = part_len.wrapping_mul(2);
            let mut i: u32 = 0;
            while i.wrapping_add(1) < num_parts {
                let start = i.wrapping_mul(part_len);
                let p_in = Digits::with_src(parts.base, start, part_len);
                let p_in2 = Digits::with_src(parts.base, start.wrapping_add(part_len), part_len);
                let m_in = Digits::with_src(multipliers.base, start, part_len);
                let m_in2 = Digits::with_src(multipliers.base, start.wrapping_add(part_len), part_len);
                let p_out = RWDigits::with_src(new_parts, start, new_part_len);
                let m_out = RWDigits::with_src(new_multipliers, start, new_part_len);
                // p[j] = p[i] * m[i+1] + p[i+1]
                self.multiply(p_out, p_in, m_in2);
                if self.should_terminate() {
                    return;
                }
                add_and_return_overflow(p_out, p_in2);
                // m[j] = m[i] * m[i+1]
                if i > 0 {
                    let mut copied = false;
                    if i > 2 {
                        let prev_start = (i - 2).wrapping_mul(part_len);
                        let m_in_prev = Digits::with_src(multipliers.base, prev_start, part_len);
                        let m_in2_prev =
                            Digits::with_src(multipliers.base, prev_start.wrapping_add(part_len), part_len);
                        if compare(m_in, m_in_prev) == 0 && compare(m_in2, m_in2_prev) == 0 {
                            copied = true;
                            let m_out_prev = Digits::with_src(new_multipliers.base, prev_start, new_part_len);
                            for k in 0..new_part_len {
                                Ptr::to(&mut m_out.index(k)).assign(m_out_prev.index(k));
                            }
                        }
                    }
                    if !copied {
                        self.multiply(m_out, m_in, m_in2);
                        if self.should_terminate() {
                            return;
                        }
                    }
                }
                i = i.wrapping_add(2);
            }
            // Trailing last part (if {num_parts} was odd).
            if i < num_parts {
                let p_in = Digits::with_src(parts.base, i.wrapping_mul(part_len), part_len);
                let m_in = Digits::with_src(multipliers.base, i.wrapping_mul(part_len), part_len);
                let p_out = RWDigits::with_src(new_parts, i.wrapping_mul(part_len), new_part_len);
                let m_out = RWDigits::with_src(new_multipliers, i.wrapping_mul(part_len), new_part_len);
                let mut k: u32 = 0;
                while k < p_in.len() {
                    Ptr::to(&mut p_out.index(k)).assign(p_in.index(k));
                    k += 1;
                }
                while k < p_out.len() {
                    Ptr::to(&mut p_out.index(k)).assign(0);
                    k += 1;
                }
                k = 0;
                while k < m_in.len() {
                    Ptr::to(&mut m_out.index(k)).assign(m_in.index(k));
                    k += 1;
                }
                while k < m_out.len() {
                    Ptr::to(&mut m_out.index(k)).assign(0);
                    k += 1;
                }
                i = i.wrapping_add(2);
            }
            num_parts = i >> 1;
            part_len = new_part_len;
            let new_temp = multipliers;
            parts = new_parts;
            multipliers = new_multipliers;
            temp = new_temp;
        }
        // Z might be bigger than we requested; be robust towards that.
        let mut i = part_len;
        while i < z.len() {
            Ptr::to(&mut z.index(i)).assign(0);
            i += 1;
        }
    }

    /// Specialized algorithms for power-of-two radixes. Designed to work with
    /// {parse_power_two}: {max_multiplier} isn't saved, but {radix} is, and
    /// {last_multiplier} has special meaning, namely the number of unpopulated bits
    /// in the last part.
    /// For these radixes, {parts} already is a list of correct bit sequences, we
    /// just have to put them together in the right way:
    /// - The parts are currently in reversed order. The highest-index parts[i]
    ///   will go into Z[0].
    /// - All parts, possibly except for the last, are maximally populated.
    /// - A maximally populated part stores a non-fractional number of characters,
    ///   i.e. the largest fitting multiple of {char_bits} of it is populated.
    /// - The populated bits in a part are at the low end.
    /// - The number of unused bits in the last part is stored in
    ///   {accumulator->last_multiplier}.
    ///
    /// Example: Given the following parts vector, where letters are used to
    /// label bits, bit order is big endian (i.e. [00000101] encodes "5"),
    /// 'x' means "unpopulated", DIGIT_BITS == 8, radix == 8, and char_bits == 3:
    ///
    ///     parts[0] -> [xxABCDEF][xxGHIJKL][xxMNOPQR][xxxxxSTU] <- parts[3]
    ///
    /// We have to assemble the following result:
    ///
    ///         Z[0] -> [NOPQRSTU][FGHIJKLM][xxxABCDE] <- Z[2]
    pub unsafe fn from_string_base_power_of_two(&self, z: RWDigits, accumulator: Ptr<FromStringAccumulator>) {
        let num_parts = accumulator.result_length();
        let parts: Ptr<usize> = if accumulator.heap_parts.empty() {
            accumulator.stack_parts.p().cast()
        } else {
            accumulator.heap_parts.data()
        };
        let radix = accumulator.radix;
        let char_bits = bit_length(radix as i32 - 1);
        let unused_last_part_bits = accumulator.last_multiplier as i32;
        let unused_part_bits: i32 = rt::rem(DIGIT_BITS, char_bits);
        let max_part_bits = DIGIT_BITS.wrapping_sub(unused_part_bits);
        let mut z_index: u32 = 0;
        let mut part_index = num_parts.wrapping_sub(1) as i32;
        // If the last part is fully populated, then all parts must be, and we can
        // simply copy them (in reversed order).
        if unused_last_part_bits == 0 {
            while part_index >= 0 {
                let a = *parts.offset(part_index as isize);
                Ptr::to(&mut z.index(z_index)).assign(a);
                part_index -= 1;
                z_index = z_index.wrapping_add(1);
            }
            while z_index < z.len() {
                Ptr::to(&mut z.index(z_index)).assign(0);
                z_index += 1;
            }
            return;
        }
        // Otherwise we have to shift parts contents around as needed.
        // Holds the next Z digit that we want to store...
        let mut digit = *parts.offset(part_index as isize);
        part_index = part_index.wrapping_sub(1);
        // ...and the number of bits (at the right end) we already know.
        let mut digit_bits = DIGIT_BITS.wrapping_sub(unused_last_part_bits);
        while part_index >= 0 {
            // Holds the last part that we read from {parts}...
            let mut part: usize = 0;
            // ...and the number of bits (at the right end) that we haven't used yet.
            let mut part_bits: i32 = 0;
            while digit_bits < DIGIT_BITS {
                part = *parts.offset(part_index as isize);
                part_index = part_index.wrapping_sub(1);
                part_bits = max_part_bits;
                digit |= part.wrapping_shl(digit_bits as u32);
                let part_shift = DIGIT_BITS.wrapping_sub(digit_bits);
                if part_shift > part_bits {
                    digit_bits = digit_bits.wrapping_add(part_bits);
                    part = 0;
                    part_bits = 0;
                    if part_index < 0 {
                        break;
                    }
                } else {
                    digit_bits = DIGIT_BITS;
                    part = part.wrapping_shr(part_shift as u32);
                    part_bits = part_bits.wrapping_sub(part_shift);
                }
            }
            Ptr::to(&mut z.index(z_index)).assign(digit);
            z_index = z_index.wrapping_add(1);
            digit = part;
            digit_bits = part_bits;
        }
        if digit_bits > 0 {
            Ptr::to(&mut z.index(z_index)).assign(digit);
            z_index = z_index.wrapping_add(1);
        }
        while z_index < z.len() {
            Ptr::to(&mut z.index(z_index)).assign(0);
            z_index += 1;
        }
    }

    pub unsafe fn from_string(&self, z: RWDigits, accumulator: Ptr<FromStringAccumulator>) {
        if accumulator.inline_everything {
            let mut i: u32 = 0;
            while i < accumulator.stack_parts_used {
                Ptr::to(&mut z.index(i)).assign(*accumulator.stack_parts.p().cast::<usize>().offset(i as isize));
                i += 1;
            }
            while i < z.len() {
                Ptr::to(&mut z.index(i)).assign(0);
                i += 1;
            }
        } else if accumulator.stack_parts_used == 0 {
            let mut i: u32 = 0;
            while i < z.len() {
                Ptr::to(&mut z.index(i)).assign(0);
                i += 1;
            }
        } else if is_power_of_two(accumulator.radix as i32) {
            self.from_string_base_power_of_two(z, accumulator);
        } else if accumulator.result_length() < FROM_STRING_LARGE_THRESHOLD {
            self.from_string_classic(z, accumulator);
        } else {
            self.from_string_large(z, accumulator);
        }
    }
}

impl Processor {
    /// Z := the contents of {accumulator}.
    /// Assume that this leaves {accumulator} in unusable state.
    pub unsafe fn from_string(&self, z: RWDigits, accumulator: Ptr<FromStringAccumulator>) -> Status {
        let impl_ = self.p().cast::<ProcessorImpl>();
        impl_.from_string(z, accumulator);
        impl_.get_and_clear_status()
    }
}
