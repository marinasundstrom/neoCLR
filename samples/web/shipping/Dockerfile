# syntax=docker/dockerfile:1
FROM mcr.microsoft.com/dotnet/sdk:10.0 AS build
ARG SDK_ARCHIVE=neoclr-preview24-linux-x64.tar.gz
COPY --from=kit ${SDK_ARCHIVE} /tmp/kit.tar.gz
RUN tar -xzf /tmp/kit.tar.gz -C /opt
ENV NeoClrBundleRoot=/opt/neoclr-linux-x64
ENV PATH="/opt/neoclr-linux-x64/sdk/bin:${PATH}"
WORKDIR /src
COPY samples/shipping-labels/ShippingLabels samples/shipping-labels/ShippingLabels
COPY samples/web/shipping samples/web/shipping
RUN rvnc neoclr --project samples/web/shipping/ShippingQuotes.rvnproj --no-build-references && \
    mkdir -p /app /runtime/bin /runtime/lib && cd samples/web/shipping && \
    cp -R bin/neoclr/ShippingQuotes.dll account public resources quote.html /app/ && \
    cp "$NeoClrBundleRoot"/bin/* /runtime/bin/ && \
    cp "$NeoClrBundleRoot"/lib/*.dll "$NeoClrBundleRoot"/lib/System.runtime.neox /runtime/lib/ && \
    cp "$NeoClrBundleRoot/lib/bundle.json" /runtime/lib/ && \
    cp -R "$NeoClrBundleRoot"/LICENSE "$NeoClrBundleRoot"/THIRD_PARTY_NOTICES.md "$NeoClrBundleRoot"/licenses /runtime/

FROM mcr.microsoft.com/dotnet/runtime-deps:10.0
COPY --from=build /runtime /opt/neoclr
WORKDIR /app
COPY --from=build /app .
USER app
ENTRYPOINT ["/opt/neoclr/bin/neoclr", "run", "ShippingQuotes.dll", "--"]
CMD ["5080", "5432"]
