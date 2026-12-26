module brisc8_soc(
    input logic clock,
    input logic reset
);
    logic [7:0] bus_rdata, bus_wdata, bus_addr;
    logic bus_ctl_rw, bus_ctl_io;

    assign bus_rdata = bus_ctl_io ? 'h00 : ram_rdata;
    brisc8_cpu cpu (
        .clock(clock),
        .reset(reset),
        .bus_rdata(bus_rdata),

        .bus_wdata(bus_wdata),
        .bus_addr(bus_addr),
        .bus_ctl_rw(bus_ctl_rw),
        .bus_ctl_io(bus_ctl_io)
    );

    logic [7:0] ram_rdata;
    ram ram (
        .bus_wdata(bus_wdata),
        .bus_addr(bus_addr),
        .clock(clock),
        .bus_ctl_rw(bus_ctl_rw | bus_ctl_io),
    
        .bus_rdata(ram_rdata)
    );
endmodule
