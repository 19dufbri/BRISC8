module ram(
    input logic [7:0] bus_wdata,
    input logic [7:0] bus_addr,
    input logic clock,
    input logic bus_ctl_rw,
    
    output logic [7:0] bus_rdata
);
    logic [7:0] mem [0:255];

    `ifdef VERILATOR
        import "DPI-C" function void dpi_load_byte(input byte unsigned addr, output byte unsigned data);

        initial begin
            for (int i = 0; i < 256; i++) begin
                byte unsigned b;
                dpi_load_byte(i[7:0], b);
                mem[i] = b;
            end
        end
    `else
        initial $readmemh("program.hex", mem);
    `endif

    always_ff @(negedge clock) begin
        if (!bus_ctl_rw) begin
            mem[bus_addr] <= bus_wdata;
        end
        bus_rdata <= mem[bus_addr];
    end
endmodule
