use std::{collections::HashMap, sync::LazyLock};

use crate::{
    action::Action::{self, *},
    output::Output,
};

// write 0:
// 0 - empty
// 1 - load mar high
// 2 - load mar low
// 3 - load sp high
// 4 - load sp low
// 5 - mem write
// 6 - z write
// 7 - ir write
//
// write 1:
// 8 - a write
// 9 - b write
// 10 - flag write bus
// 11 - pc load low
// 12 - pc load high
// 13 - x write
// 14 - y write
// 15 - ir2 write

// bout 0:
// 0 - empty
// 1 - abus low
// 2 - abus high
// 3 - mem read
// 4 - mar cnt
// 5 - z bout
// 6 - x bout
// 7 - y bout
// bout 1:
// 8 - unused
// 9 - unused
// 10 - a bout
// 11 - keyb bout
// 12 - b bout
// 13 - f bout
// 14 - flag bout
// 15 - halt
//
// aout:
// 0 - empty
// 1 - sp aout
// 2 - mar aout
// 3 - pc aout
//
// other:
// 0 - empty
// 1 - flag reg write
// 2 - reset micro
// 3 - flag select actions enable
//
// flag select actions:
// 0 - vram write
// 1 - vram read
// 2 - sp dec
// 3 - sp inc
// 4 - y shift right
// 5 - y shift left
// 6 - x shift left
// 7 - x shift right




static ABUS_LOW: LazyLock<Output> = LazyLock::new(|| Output::from_bout(1));
static ABUS_HIGH: LazyLock<Output> = LazyLock::new(|| Output::from_bout(2));

static SP_ADDR: LazyLock<Output> = LazyLock::new(|| Output::from_addr(1));
static MAR_ADDR: LazyLock<Output> = LazyLock::new(|| Output::from_addr(2));
static PC_ADDR: LazyLock<Output> = LazyLock::new(|| Output::from_addr(3));

static EXTRA_ACTIONS_EN: LazyLock<Output> = LazyLock::new(|| Output::from_other(3));

static ACTION_TO_OUTPUT_MAP: LazyLock<HashMap<Action, Output>> = LazyLock::new(|| {
    HashMap::from([
        (Halt, Output::from_bout(15)),
        (Nop, Output::new()),
        (Reset, Output::from_other(2)),
        // addr regs cnt
        (PcCnt, Output::from_pc_cnt(true)),
        (MarCnt, Output::from_bout(4)),
        // addr regs addr
        (PcAddr, *PC_ADDR),
        (MarAddr, *MAR_ADDR),
        (SpAddr, *SP_ADDR),
        // registers bout
        (ABout, Output::from_bout(10)),
        (BBout, Output::from_bout(12)),
        (XBout, Output::from_bout(6)),
        (YBout, Output::from_bout(7)),
        (ZBout, Output::from_bout(5)),
        (PcLoBout, [*PC_ADDR, *ABUS_LOW].into()),
        (PcHiBout, [*PC_ADDR, *ABUS_HIGH].into()),
        (MarLoBout, [*MAR_ADDR, *ABUS_LOW].into()),
        (MarHiBout, [*MAR_ADDR, *ABUS_HIGH].into()),
        (SpLoBout, [*SP_ADDR, *ABUS_LOW].into()),
        (SpHiBout, [*SP_ADDR, *ABUS_HIGH].into()),
        (KeybBout, Output::from_bout(11)),
        (FlagsBout, Output::from_bout(14)),
        (FAluBout, Output::from_bout(13)),
        // registers write
        (AWrite, Output::from_write(8)),
        (BWrite, Output::from_write(9)),
        (XWrite, Output::from_write(13)),
        (YWrite, Output::from_write(14)),
        (ZWrite, Output::from_write(6)),
        (PcLoWrite, Output::from_write(11)),
        (PcHiWrite, Output::from_write(12)),
        (MarLoWrite, Output::from_write(2)),
        (MarHiWrite, Output::from_write(1)),
        (SpLoWrite, Output::from_write(4)),
        (SpHiWrite, Output::from_write(3)),
        (FlagsWrite, Output::from_write(10)),
        // ir regs
        (IrWrite, Output::from_write(7)),
        (Ir2Write, Output::from_write(15)),
        // mem read/write
        (MemRead, Output::from_bout(3)),
        (MemWrite, Output::from_write(5)),
        // vram read/write
        (
            VramWrite,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(0)].into(),
        ),
        (
            VramRead,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(1)].into(),
        ),
        (
            SpDec,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(2)].into(),
        ),
        (
            SpInc,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(3)].into(),
        ),
        (
            YShiftRight,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(4)].into(),
        ),
        (
            YShiftLeft,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(5)].into(),
        ),
        (
            XShiftLeft,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(6)].into(),
        ),
        (
            XShiftRight,
            [*EXTRA_ACTIONS_EN, Output::from_flag_select(7)].into(),
        ),
        // TODO: flags
        // flags
        (FlagDirect, Output::from_flag_select(0)),
        (FlagCarry, Output::from_flag_select(1)),
        (FlagEq, Output::from_flag_select(2)),
        (FlagNotZero, Output::from_flag_select(3)),
        (Flag5, Output::from_flag_select(4)),
        (Flag6, Output::from_flag_select(5)),
        (Flag7, Output::from_flag_select(6)),
        (Flag8, Output::from_flag_select(7)),
        // 1 - flag reg write
        (FlagWriteAlu, Output::from_other(1)),
    ])
});

impl Action {
    pub fn to_output(&self) -> Output {
        *ACTION_TO_OUTPUT_MAP.get(self).unwrap()
    }
}
