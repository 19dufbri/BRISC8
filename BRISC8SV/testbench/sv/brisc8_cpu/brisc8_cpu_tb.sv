module brisc8_cpu_tb
    import brisc8_pkg::*;
(
    input logic clock,
    input logic reset,
    input logic halt,
    input logic [7:0] bus_rdata,

    output logic [7:0] bus_wdata,
    output logic [7:0] bus_addr,
    output logic bus_ctl_rw,
    output logic bus_ctl_io,

    output logic dbg_phase,
    output logic [7:0] dbg_instruction,
    output logic dbg_ctl_pc_inc,
    output logic [7:0] dbg_reg_state_0,
    output logic [7:0] dbg_reg_state_1,
    output logic [7:0] dbg_reg_state_2,
    output logic [7:0] dbg_reg_state_3

);
    brisc8_cpu cpu (
        .clock(clock),
        .reset(reset),
        .halt(halt),
        .bus_rdata(bus_rdata),
        .bus_wdata(bus_wdata),
        .bus_addr(bus_addr),
        .bus_ctl_rw(bus_ctl_rw),
        .bus_ctl_io(bus_ctl_io)
    );

    assign dbg_phase = cpu.control.phase;
    assign dbg_instruction = cpu.control.instruction;
    assign dbg_ctl_pc_inc = cpu.control.ctl_pc_inc;
    assign dbg_reg_state_0 = cpu.regs.data_out_decode[0];
    assign dbg_reg_state_1 = cpu.regs.data_out_decode[1];
    assign dbg_reg_state_2 = cpu.regs.data_out_decode[2];
    assign dbg_reg_state_3 = cpu.regs.data_out_decode[3];
endmodule
