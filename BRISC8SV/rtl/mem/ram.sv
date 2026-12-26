module ram(
    input logic [7:0] bus_wdata,
    input logic [7:0] bus_addr,
    input logic clock,
    input logic bus_ctl_rw,
    
    output logic [7:0] bus_rdata
);
    logic [7:0] mem [0:255];

    //initial $readmemh("program.hex", mem);

    always_ff @(negedge clock) begin
        if (!bus_ctl_rw) begin
            mem[bus_addr] <= bus_wdata;
        end
        bus_rdata <= mem[bus_addr];
    end
endmodule
