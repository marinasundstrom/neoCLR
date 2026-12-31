# syntax=docker/dockerfile:1
FROM mcr.microsoft.com/dotnet/sdk:10.0 AS build
COPY --from=kit neoclr-linux-x64.tar.gz /tmp/kit.tar.gz
RUN tar -xzf /tmp/kit.tar.gz -C /opt
ENV NeoClrBundleRoot=/opt/neoclr-linux-x64
ENV PATH="/opt/neoclr-linux-x64/sdk/bin:${PATH}"
WORKDIR /src
COPY runtime/NativeLibrary.props runtime/
COPY runtime/System.Runtime/src/System.Runtime/ownership.json runtime/System.Runtime/src/System.Runtime/
COPY runtime/System.Data.PostgreSql/src/System.Data.PostgreSql runtime/System.Data.PostgreSql/src/System.Data.PostgreSql
COPY runtime/System.Runtime/src/System.Runtime/System.Runtime.rvnproj runtime/System.Runtime/src/System.Runtime/
COPY runtime/System.Data/src/System.Data/System.Data.rvnproj runtime/System.Data/src/System.Data/
COPY runtime/System.Networking/src/System.Networking/System.Networking.rvnproj runtime/System.Networking/src/System.Networking/
RUN for name in System.Runtime System.Data System.Networking; do \
      dir="runtime/$name/src/$name/bin/neoclr"; mkdir -p "$dir"; cp "$NeoClrBundleRoot/lib/$name.dll" "$dir/"; \
    done && \
    rvnc neoclr --project runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/System.Data.PostgreSql.rvnproj --no-build-references && \
    cp runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/bin/neoclr/System.Data.PostgreSql.dll "$NeoClrBundleRoot/lib/"
COPY samples/shipping-labels/ShippingLabels samples/shipping-labels/ShippingLabels
COPY samples/web/shipping samples/web/shipping
RUN rvnc neoclr --project samples/web/shipping/ShippingQuotes.rvnproj --no-build-references && \
    mkdir -p /app /runtime/bin /runtime/lib && cd samples/web/shipping && \
    cp -R bin/neoclr/ShippingQuotes.dll account public resources quote.html /app/ && \
    cp "$NeoClrBundleRoot"/bin/* /runtime/bin/ && \
    cp "$NeoClrBundleRoot"/lib/*.dll "$NeoClrBundleRoot"/lib/System.runtime.neox /runtime/lib/ && \
    hash=$(sha256sum /runtime/lib/System.Data.PostgreSql.dll | cut -d' ' -f1) && \
    sed -E "s/(\"System\.Data\.PostgreSql\.dll\": \")[0-9a-f]{64}/\1$hash/" "$NeoClrBundleRoot/lib/bundle.json" > /runtime/lib/bundle.json && \
    cp -R "$NeoClrBundleRoot"/LICENSE "$NeoClrBundleRoot"/THIRD_PARTY_NOTICES.md "$NeoClrBundleRoot"/licenses /runtime/

FROM mcr.microsoft.com/dotnet/runtime-deps:10.0
COPY --from=build /runtime /opt/neoclr
WORKDIR /app
COPY --from=build /app .
USER app
ENTRYPOINT ["/opt/neoclr/bin/neoclr", "run", "ShippingQuotes.dll", "--"]
CMD ["5080", "5432"]
