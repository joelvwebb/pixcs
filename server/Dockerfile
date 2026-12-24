# One static program and nothing else. It keeps everything in /data.
FROM scratch
COPY pixcs-server /pixcs-server
ENV PIXCS_DATA=/data
VOLUME ["/data"]
EXPOSE 19981
ENTRYPOINT ["/pixcs-server"]
