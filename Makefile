TARGET    = target/release/dat-dump
DAT_FILE  = out/geosite.dat
KEYS      = "CATEGORY-ADS-ALL,GEOLOCATION-!CN,GFW"

.PHONY: dump run all clean

# 编译目标
$(TARGET):
	cargo build --release

# 下载 geosite.dat
$(DAT_FILE):
	bash scripts/dl.sh

# 执行 dump（依赖编译和数据文件）
dump: $(TARGET) $(DAT_FILE)
	$(TARGET) --path $(DAT_FILE) --keys $(KEYS)

# 开发调试时运行（cargo run 而不是 release 二进制）
run: $(DAT_FILE)
	cargo run -- --path $(DAT_FILE) --keys $(KEYS)

# 清理构建和数据
clean:
	cargo clean
	rm -f $(DAT_FILE)