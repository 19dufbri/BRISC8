module brisc8_soc_tb(
    input logic clock,
    input logic reset,
    output logic halt,

    input logic [7:0] dbg_ram_addr,
    output logic [7:0] dbg_ram_data
);
    brisc8_soc soc (
        .clock(clock),
        .reset(reset),
        .halt(halt)
    );

    assign dbg_ram_data = soc.ram.mem[dbg_ram_addr];
endmodule
